# radwio — Bug Fix Report

This report documents the bugs identified during the repository-wide functional verification and audit, the fixes implemented, and the verification performed for each fix.

---

## Summary of Fixed Issues

### 1. Blocking Network I/O on the UI Thread & Discarded Update Check Results
- **Location:** `crates/radwio-app/src/app.rs` (`RadwioApp::ui`), `crates/radwio-app/src/worker.rs` (`WorkerCommand::CheckForUpdates`, `WorkerResponse::UpdateCheckResult`)
- **Problem:** `RadwioApp::ui` previously executed `let _ = check_for_update(env!("CARGO_PKG_VERSION"), REPOSITORY);` synchronously on the `eframe` UI thread every 5 seconds. Because `check_for_update` performs a blocking HTTPS request via `minreq` with a 10-second timeout, offline or rate-limited environments stalled the UI thread, exhausted GitHub's unauthenticated rate limit, and discarded the result (`let _ =`).
- **Root Cause:** Synchronous network call placed inside the immediate-mode render loop with its return value ignored.
- **Fix:** Removed the periodic blocking call from `RadwioApp::ui`. Added `WorkerCommand::CheckForUpdates` and `WorkerResponse::UpdateCheckResult` in `worker.rs`, spawning a dedicated background thread for the GitHub API query so neither the UI thread nor the SQLite/simulation worker loop blocks. `RadwioApp::poll_worker_responses` updates `latest_github_version`, `latest_release_url`, `update_checked_once`, `update_check_in_flight`, and `update_check_error`.
- **Verification:** Confirmed via `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (including `updates::tests`), and UI render checks.

### 2. Dead "Check for updates" Button & Missing Status Feedback in Settings
- **Location:** `crates/radwio-ui/src/views/settings.rs` (`SettingsView::show`, `UpdateInfo`), `crates/radwio-app/src/app.rs`
- **Problem:** Clicking `"Check for updates"` in Settings executed an empty placeholder comment `{ // The update logic is handled in the app; this is just a placeholder }`. Additionally, the UI gave no indication when the application was already up to date because `latest_version` remained empty.
- **Root Cause:** Unwired UI callback and missing `is_checking` / `checked_once` / `release_url` fields on `UpdateInfo`.
- **Fix:** Extended `UpdateInfo` and `SettingsView::show` with `on_check_updates: &mut bool`, `is_checking`, `checked_once`, and `release_url`. Clicking `"Check for updates"` now triggers a background check, disables the button while `"Checking..."`, displays `"Up to date (vX.Y.Z)"` when current, shows `"Available: vX.Y.Z"` plus a clickable GitHub release hyperlink when a newer version is found, and surfaces errors clearly.
- **Verification:** Covered in `radwio_ui::tests::test_all_views_and_dual_wio_nodes_render_at_1280x720_and_1920x1080`.

### 3. Misleading Editable SQLite Path in Settings
- **Location:** `crates/radwio-ui/src/views/settings.rs` (`SettingsView::show`)
- **Problem:** `SettingsView` rendered `&mut db_path` as an editable `egui::TextEdit::singleline`, allowing users to type a new database file path even though `SimulationWorker` opens the database once at startup and ignores UI edits to `db_path`.
- **Root Cause:** Read-only runtime configuration exposed as an editable control without backend reload support.
- **Fix:** Replaced the fake mutable `TextEdit` with an explicit read-only monospace display frame (`db_path: &str`) showing the active SQLite path and noting the `RADWIO_DB` startup environment override.
- **Verification:** Compiled and verified in `SettingsView::show` render tests across Dark and Light modes.

### 4. Hardware vs. Simulation Data Bleeding on Dashboard & Mode Switch
- **Location:** `crates/radwio-app/src/app.rs` (`RadwioApp::ui`, `RadwioApp::poll_worker_responses`)
- **Problem:**
  1. In Hardware Mode (`!is_simulation_mode`), `RadwioApp::ui` still passed `&self.packets` and `&self.events` (simulation buffers) to `DashboardView::show`, causing Dashboard streams and charts to display simulation data instead of hardware data.
  2. Toggling between Simulation and Hardware in `TopToolbar` did not immediately recompute `self.stats`, leaving stale metrics visible until a new packet arrived.
  3. Incoming `WorkerResponse::SimulationUpdate` / `BatchDone` messages overwrote `self.stats` even when Hardware Mode was active.
- **Root Cause:** Mode branching existed for `BottomPanel` and `AnalyzerView`, but was omitted from `DashboardView::show` and mode-transition handling.
- **Fix:** Routed `dash_packets` and `dash_events` to `&self.hardware_packets` / `&self.hardware_events` when `!self.is_simulation_mode`, guarded simulation stat recomputation behind `if self.is_simulation_mode`, and immediately recomputed `self.stats` from the active mode's packet buffer upon switching `is_simulation_mode`.
- **Verification:** Verified compilation, static analysis (`clippy -D warnings`), and workspace unit/UI tests.

### 5. Hardware Experiments Saved Simulation Packet History
- **Location:** `crates/radwio-app/src/worker.rs`, `crates/radwio-app/src/app.rs`
- **Problem:** Saving an experiment from Hardware Mode passed `DataSource::Hardware` to `WorkerCommand::SaveExperiment`, but the worker unconditionally read `engine.packet_history` (the virtual simulator buffer) when computing packet counts and inserting rows into `packets`.
- **Root Cause:** `WorkerCommand::SaveExperiment` lacked a packet payload override for Hardware Mode sessions.
- **Fix:** Added `packets: Option<Vec<Packet>>` to `WorkerCommand::SaveExperiment`. Simulation Mode passes `None` (using `engine.packet_history`), while Hardware Mode passes `Some(self.hardware_packets.clone())`. Also propagated topology/packet write errors as `WorkerResponse::Error` instead of ignoring them with `let _ =`.
- **Verification:** Tested via `cargo test --workspace` (including `simulation_flow.rs` and `radwio-storage` CRUD tests).

### 6. Silent Backend Errors (`WorkerResponse::Error`)
- **Location:** `crates/radwio-app/src/app.rs`
- **Problem:** `WorkerResponse::Error(err)` was only logged via `tracing::error!`, leaving database save/load/delete failures invisible to desktop users.
- **Root Cause:** No UI error banner state connected to `WorkerResponse::Error`.
- **Fix:** Added `last_worker_error: Option<String>` on `RadwioApp` and rendered a dismissible styled error banner at the top of `egui::CentralPanel` whenever a worker error occurs.
- **Verification:** Verified compilation, styling in both Dark and Light palettes, and clippy cleanliness.

### 7. Non-Finite Float & Invalid Voltage Acceptance in PPK2 CSV Import
- **Location:** `crates/radwio-import/src/lib.rs` (`PPK2Dataset::parse_csv_with_metadata`)
- **Problem:** Rust's `f64::from_str` accepts `"NaN"` and `"inf"`, and `parse_csv_with_metadata` accepted `supply_voltage_v <= 0.0`, which could silently produce `NaN`, infinite metrics, or non-positive energy totals (`mWh`).
- **Root Cause:** Missing `.is_finite()` and positive-voltage guards during CSV parsing.
- **Fix:** Added explicit validation rejecting non-finite timestamps/currents (`!time_val.is_finite() || !curr_val.is_finite()`) and invalid supply voltages (`!supply_voltage_v.is_finite() || supply_voltage_v <= 0.0`) with descriptive `ImportError::InvalidFormat` messages.
- **Verification:** Added `radwio_import::tests::test_rejects_nan_and_invalid_voltage` and verified all 4 `radwio-import` unit tests pass.
