#![cfg_attr(windows, windows_subsystem = "windows")]
#![cfg_attr(not(windows), allow(dead_code))]
mod engine;
mod export;
mod i18n;
mod model;
#[cfg(windows)]
mod net;
mod registry;
#[cfg(windows)]
mod windows;
fn main() {
    #[cfg(windows)]
    windows::run()
}
mod app;
#[cfg(test)]
mod integration;
#[cfg(windows)]
mod paint;
#[cfg(test)]
mod preview;
mod ui;

#[cfg(windows)]
mod connection;
mod jobs;
mod services;
