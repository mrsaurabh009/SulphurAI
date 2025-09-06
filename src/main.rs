// Prevents additional console window on Windows in release mode
#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use tauri::{CustomMenuItem, Menu, MenuItem, Submenu};
use std::collections::HashMap;

mod core;
mod commands;

use commands::{
    ai_generate_command, ai_explain_command, execute_command,
    get_workflows, create_workflow, execute_workflow
};

fn main() {
    // Initialize logging
    tracing_subscriber::fmt::init();

    // Create the menu
    let quit = CustomMenuItem::new("quit".to_string(), "Quit");
    let close = CustomMenuItem::new("close".to_string(), "Close");
    let preferences = CustomMenuItem::new("preferences".to_string(), "Preferences");
    
    let submenu = Submenu::new("File", Menu::new().add_item(preferences).add_native_item(MenuItem::Separator).add_item(close).add_item(quit));
    let menu = Menu::new().add_submenu(submenu);

    tauri::Builder::default()
        .menu(menu)
        .on_menu_event(|event| {
            match event.menu_item_id() {
                "quit" => {
                    std::process::exit(0);
                }
                "close" => {
                    event.window().close().unwrap();
                }
                "preferences" => {
                    // TODO: Open preferences window
                    println!("Opening preferences...");
                }
                _ => {}
            }
        })
        .manage(core::AppState::new())
        .invoke_handler(tauri::generate_handler![
            ai_generate_command,
            ai_explain_command,
            execute_command,
            get_workflows,
            create_workflow,
            execute_workflow
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
