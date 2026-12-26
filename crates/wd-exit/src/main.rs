#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
// 内核的 async 调用链很深，默认的递归上限不够做 Send 检查（E0275）。
#![recursion_limit = "512"]

mod backend;
mod countries;
mod system_proxy;
mod ui;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let backend = backend::Backend::start()?;
    ui::run(backend)?;
    Ok(())
}
