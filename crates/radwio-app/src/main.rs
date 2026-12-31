mod app;
mod paths;
mod updates;
mod worker;

use crossbeam_channel::unbounded;
use eframe::egui;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use app::RadwioApp;
use worker::SimulationWorker;

fn main() -> eframe::Result<()> {
    // Initialize structured logging
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Initializing radwio v{}...", env!("CARGO_PKG_VERSION"));

    let db_path = paths::default_db_path();
    tracing::info!("Using database at {}", db_path);

    let initial_theme = paths::load_theme_mode();
    radwio_ui::theme::Theme::set_mode(initial_theme);
    tracing::info!("Loaded theme preference: {}", initial_theme.label());

    // Setup worker thread channels
    let (tx_worker, rx_worker_cmd) = unbounded();
    let (tx_resp, rx_worker_resp) = unbounded();

    // Spawn background simulation & serial hardware worker threads
    let _worker_handle = SimulationWorker::spawn(rx_worker_cmd, tx_resp, &db_path);

    // Native desktop window configuration
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("radwio — Engineering Network Simulator & Analyzer")
            .with_inner_size([1380.0, 880.0])
            .with_min_inner_size([960.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        "radwio",
        native_options,
        Box::new(|cc| {
            radwio_ui::theme::Theme::apply_to_ctx(&cc.egui_ctx);
            Ok(Box::new(RadwioApp::new(
                tx_worker,
                rx_worker_resp,
                db_path.to_string(),
            )))
        }),
    )
}
