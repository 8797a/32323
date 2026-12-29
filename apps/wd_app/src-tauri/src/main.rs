//! The desktop executable. Android loads the library instead.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    wd_exit_lib::run();
}
