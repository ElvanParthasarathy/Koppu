//! `koppu.exe`. Thin launcher delegating to the `koppu` library layer.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() -> std::process::ExitCode {
    koppu::run()
}
