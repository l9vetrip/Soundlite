pub mod audio;
pub mod database;
pub mod network;
pub mod soundcloud;

use audio::AudioEngine;
use network::NetworkManager;
use serde::Serialize;
use soundcloud::SoundCloudState;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Manager, WindowEvent,
};

#[derive(Serialize)]
pub struct AppInfo {
    pub name: &'static str,
    pub version: &'static str,
    pub os: &'static str,
    pub arch: &'static str,
}

#[tauri::command]
fn get_app_info() -> AppInfo {
    AppInfo {
        name: "SoundLite",
        version: env!("CARGO_PKG_VERSION"),
        os: std::env::consts::OS,
        arch: std::env::consts::ARCH,
    }
}

#[tauri::command]
fn hide_to_tray(window: tauri::Window) -> Result<(), String> {
    window.hide().map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("soundlite=info")),
        )
        .init();

    let db_state = database::init_db().expect("Failed to initialize SQLite database");
    let audio_engine = AudioEngine::new();
    let network_manager = NetworkManager::new();
    let sc_state = SoundCloudState::new();

    tauri::Builder::default()
        .manage(db_state)
        .manage(audio_engine)
        .manage(network_manager)
        .manage(sc_state)
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            let show_item = MenuItem::with_id(app, "show", "Открыть SoundLite", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Выход", true, None::<&str>)?;
            let tray_menu = Menu::with_items(app, &[&show_item, &quit_item])?;

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&tray_menu)
                .tooltip("SoundLite")
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => {
                        if let Some(win) = app.get_webview_window("main") {
                            let _ = win.show();
                            let _ = win.set_focus();
                        }
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(win) = app.get_webview_window("main") {
                            let _ = win.show();
                            let _ = win.set_focus();
                        }
                    }
                });

            if let Some(icon) = app.default_window_icon().cloned() {
                tray_builder = tray_builder.icon(icon);
            }
            tray_builder.build(app)?;

            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let _ = window.hide();
                api.prevent_close();
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_app_info,
            hide_to_tray,
            database::db_get_kv,
            database::db_set_kv,
            database::db_add_search_term,
            database::db_get_search_history,
            database::db_get_cache_stats,
            database::db_clear_cache,
            audio::audio_play_local,
            audio::audio_pause,
            audio::audio_resume,
            audio::audio_stop,
            audio::audio_set_volume,
            audio::audio_seek,
            audio::audio_get_status,
            audio::scan_local_audio_dir,
            network::net_set_config,
            network::net_get_config,
            network::net_run_diagnostics,
            soundcloud::sc_start_oauth,
            soundcloud::sc_start_relay_oauth,
            soundcloud::sc_restore_session,
            soundcloud::sc_logout,
            soundcloud::sc_search_tracks,
            soundcloud::sc_get_likes,
            soundcloud::sc_get_home_feed,
            soundcloud::sc_play_track
        ])
        .run(tauri::generate_context!())
        .expect("error while running SoundLite");
}
