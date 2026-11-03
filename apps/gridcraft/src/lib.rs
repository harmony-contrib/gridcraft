//! OpenHarmony host for GridCraft; desktop startup stays in `main.rs`.
#![cfg(target_env = "ohos")]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

#[cfg(feature = "ohos-control")]
mod control_server;
#[allow(dead_code)]
mod logging;
mod ohos;

pub use ohos::start;
