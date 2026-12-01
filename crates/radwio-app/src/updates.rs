//! Lightweight update checking against GitHub Releases.
//!
//! This intentionally does no downloading or installation. It asks the GitHub
//! Releases API for the newest published release tag, compares it with the
//! running version, and reports whether a newer release exists. Installing an
//! update remains an explicit, user-driven action (open the release page).

use std::cmp::Ordering;

/// Repository whose releases are checked.
pub const REPOSITORY: &str = "mynameissami/radwio";

/// A newer release discovered on GitHub.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateInfo {
    /// Normalized version without a leading `v` (for example `0.2.0`).
    pub version: String,
    /// Page the user can open to download the release.
    pub url: String,
}

/// A dotted version with optional pre-release suffix.
///
/// Only the subset needed to order releases is modelled. Build metadata
/// (`+...`) is ignored, matching SemVer precedence rules.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Version {
    major: u64,
    minor: u64,
    patch: u64,
    pre: Option<String>,
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if let Some(pre) = &self.pre {
            write!(f, "-{pre}")?;
        }
        Ok(())
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch)
            .cmp(&(other.major, other.minor, other.patch))
            .then_with(|| cmp_prerelease(self.pre.as_deref(), other.pre.as_deref()))
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Parse `v1.2.3`, `1.2`, `1`, or `1.2.3-alpha.1`.
///
/// Missing minor/patch components default to zero. Anything with a
/// non-numeric core component is rejected rather than guessed.
fn parse_version(raw: &str) -> Option<Version> {
    let trimmed = raw.trim();
    let without_prefix = trimmed
        .strip_prefix('v')
        .or_else(|| trimmed.strip_prefix('V'))
        .unwrap_or(trimmed);
    // Build metadata has no effect on precedence.
    let without_build = without_prefix.split('+').next().unwrap_or(without_prefix);
    let (core, pre) = match without_build.split_once('-') {
        Some((core, pre)) => (core, Some(pre.to_string())),
        None => (without_build, None),
    };

    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    if parts.next().is_some() {
        return None;
    }

    let pre = pre.filter(|value| !value.is_empty());
    Some(Version {
        major,
        minor,
        patch,
        pre,
    })
}

/// SemVer pre-release ordering: a release outranks any pre-release of the same
/// core version, numeric identifiers compare numerically, and alphanumeric
/// identifiers compare lexically.
fn cmp_prerelease(a: Option<&str>, b: Option<&str>) -> Ordering {
    match (a, b) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(a), Some(b)) => {
            let mut a_parts = a.split('.');
            let mut b_parts = b.split('.');
            loop {
                match (a_parts.next(), b_parts.next()) {
                    (None, None) => return Ordering::Equal,
                    (None, Some(_)) => return Ordering::Less,
                    (Some(_), None) => return Ordering::Greater,
                    (Some(x), Some(y)) => {
                        let ordering = match (x.parse::<u64>(), y.parse::<u64>()) {
                            (Ok(x), Ok(y)) => x.cmp(&y),
                            (Ok(_), Err(_)) => Ordering::Less,
                            (Err(_), Ok(_)) => Ordering::Greater,
                            (Err(_), Err(_)) => x.cmp(y),
                        };
                        if ordering != Ordering::Equal {
                            return ordering;
                        }
                    }
                }
            }
        }
    }
}

/// Whether `latest` is a strictly newer version than `current`.
///
/// Unparseable input yields `false` so a malformed release tag never produces
/// a spurious update prompt.
#[allow(dead_code)]
pub fn is_newer(current: &str, latest: &str) -> bool {
    match (parse_version(current), parse_version(latest)) {
        (Some(current), Some(latest)) => latest > current,
        _ => false,
    }
}

/// GitHub API endpoint for the newest published release.
pub fn releases_api_url(repo: &str) -> String {
    format!("https://api.github.com/repos/{repo}/releases/latest")
}

/// Query GitHub for the latest release.
///
/// Returns `Ok(None)` when the local build is current, `Ok(Some(..))` when a
/// newer release exists, and `Err(..)` for network/response problems. This is
/// a blocking call and is expected to run off the UI thread.
pub fn check_for_update(current: &str, repo: &str) -> Result<Option<UpdateInfo>, String> {
    let url = releases_api_url(repo);
    let response = minreq::get(&url)
        .with_header("User-Agent", concat!("radwio/", env!("CARGO_PKG_VERSION")))
        .with_header("Accept", "application/vnd.github+json")
        .with_timeout(10)
        .send()
        .map_err(|error| format!("could not reach GitHub: {error}"))?;

    if response.status_code != 200 {
        return Err(format!(
            "GitHub returned HTTP {} while checking for updates",
            response.status_code
        ));
    }

    let body = response
        .as_str()
        .map_err(|error| format!("unreadable update response: {error}"))?;
    let json: serde_json::Value =
        serde_json::from_str(body).map_err(|error| format!("invalid update response: {error}"))?;

    let tag = json
        .get("tag_name")
        .and_then(|value| value.as_str())
        .ok_or_else(|| "update response did not include a release tag".to_string())?;
    let release_url = json
        .get("html_url")
        .and_then(|value| value.as_str())
        .map(str::to_string)
        .unwrap_or_else(|| format!("https://github.com/{repo}/releases/latest"));

    let latest = parse_version(tag).ok_or_else(|| format!("unrecognized release tag '{tag}'"))?;
    let current = parse_version(current)
        .ok_or_else(|| format!("unrecognized current version '{current}'"))?;

    if latest > current {
        Ok(Some(UpdateInfo {
            version: latest.to_string(),
            url: release_url,
        }))
    } else {
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_prefixed_and_partial_versions() {
        assert_eq!(parse_version("v0.2.0"), parse_version("0.2.0"));
        assert_eq!(parse_version("1.4"), parse_version("1.4.0"));
        assert_eq!(parse_version("2"), parse_version("2.0.0"));
        assert_eq!(
            parse_version("0.2.0-alpha.1").map(|v| v.to_string()),
            Some("0.2.0-alpha.1".to_string())
        );
    }

    #[test]
    fn rejects_malformed_versions() {
        assert!(parse_version("").is_none());
        assert!(parse_version("v").is_none());
        assert!(parse_version("latest").is_none());
        assert!(parse_version("1.2.3.4").is_none());
    }

    #[test]
    fn detects_newer_releases() {
        assert!(is_newer("0.1.0", "v0.2.0"));
        assert!(is_newer("0.1.0", "0.1.1"));
        assert!(is_newer("0.9.0", "1.0.0"));
        assert!(!is_newer("0.2.0", "0.2.0"));
        assert!(!is_newer("0.2.0", "v0.1.9"));
    }

    #[test]
    fn prerelease_ordering_follows_semver() {
        assert!(is_newer("0.2.0-alpha.1", "0.2.0"));
        assert!(is_newer("0.2.0-alpha.1", "0.2.0-alpha.2"));
        assert!(is_newer("0.2.0-alpha.2", "0.2.0-beta.1"));
        assert!(!is_newer("0.2.0", "0.2.0-rc.1"));
    }

    #[test]
    fn malformed_tags_never_trigger_an_update() {
        assert!(!is_newer("0.1.0", "not-a-version"));
        assert!(!is_newer("bad-local", "0.2.0"));
    }

    #[test]
    fn api_url_targets_latest_release() {
        assert_eq!(
            releases_api_url(REPOSITORY),
            "https://api.github.com/repos/mynameissami/radwio/releases/latest"
        );
    }
}
