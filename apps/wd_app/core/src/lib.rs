//! Everything the desktop client does apart from drawing: the account and its
//! plan, traffic reporting, and driving the engine sidecar. The interface is
//! the web page in `apps/wd_web`; it receives JSON state and sends JSON
//! actions.

pub mod account;
pub mod app;
pub mod engine;
pub mod exit;
pub mod store;
pub mod usage;
pub mod vault;

#[cfg(test)]
mod app_tests;
