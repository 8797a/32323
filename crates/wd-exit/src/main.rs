#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod backend;
mod countries;
mod ui;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let backend = backend::Backend::start()?;
    ui::run(backend)?;
    Ok(())
}
