#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use epic_transfer::commands;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::list_games,
            commands::list_drives,
            commands::plan_move,
            commands::start_move,
            commands::cancel_move,
            commands::skip_verify,
            commands::epic_running,
            commands::close_epic,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
