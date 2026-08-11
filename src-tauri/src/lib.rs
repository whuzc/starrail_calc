mod commands;

pub use commands::*;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::get_all_data,
            commands::calculate_damage,
            commands::balance_substats,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
