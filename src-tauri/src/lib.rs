mod secure_storage;
use tauri::Manager;
use tauri_plugin_deep_link::DeepLinkExt;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default();

    #[cfg(desktop)]
    {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            println!("a new app instance was opened with {argv:?} and the deep link event was already triggered");
            if let Some(window) = app.get_webview_window("main") {
                for (action, result) in [
                    ("show", window.show()),
                    ("unminimize", window.unminimize()),
                    ("focus", window.set_focus()),
                ] {
                    if let Err(error) = result {
                        eprintln!("failed to {action} the main window: {error}");
                    }
                }
            }
        }));
    }

    builder = builder
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_deep_link::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            secure_storage::storage_set,
            secure_storage::storage_get,
            secure_storage::storage_exists,
            secure_storage::storage_delete,
            secure_storage::storage_replace,
            secure_storage::storage_set_json,
            secure_storage::storage_get_json,
            secure_storage::storage_set_many,
            secure_storage::storage_delete_many,
        ])
        .setup(|app| {
            #[cfg(any(target_os = "windows", target_os = "linux"))]
            if let Err(error) = app.deep_link().register_all() {
                eprintln!("failed to register deep-link schemes: {error}");
            }
            Ok(())
        });

    builder
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}