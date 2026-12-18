//! Koppu customization layer built on top of `arke_app`.
//!
//! Keep custom branding, presets, and feature modules isolated here so upstream
//! Arke updates stay conflict-free.

/// Product display name used by the Koppu layer.
pub const APP_NAME: &str = "Koppu";
/// Koppu repository URL.
pub const SOURCE_URL: &str = "https://github.com/ElvanParthasarathy/Koppu";

/// Launches Koppu using the underlying `arke_app` runtime with Koppu branding.
pub fn run() -> std::process::ExitCode {
    arke_app::run_with(arke_app::BrandConfig {
        app_name: APP_NAME,
        source_url: SOURCE_URL,
        default_accent_windows: true,
        windows11_layout: true,
    })
}
