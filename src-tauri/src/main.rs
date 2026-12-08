#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod model;
mod native;
use model::{DeckState, Store};
use native::{Monitor, Snapshot};
use tauri::{Manager, WindowEvent, menu::{Menu, MenuItem}, tray::TrayIconBuilder};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};
use std::sync::Mutex;

#[tauri::command]
fn load_deck(store: tauri::State<'_, Store>) -> Result<DeckState, String> { store.load() }
#[tauri::command]
fn save_deck(store: tauri::State<'_, Store>, deck: DeckState) -> Result<(), String> { store.save(&deck) }
#[tauri::command]
async fn snapshot(app: tauri::AppHandle) -> Result<Snapshot,String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<Mutex<Monitor>>();
        let mut monitor = state.lock().map_err(|_| "Monitor unavailable".to_string())?;
        Ok(monitor.sample())
    }).await.map_err(|e| e.to_string())?
}
fn show_main(app: &tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show(); let _ = w.unminimize(); let _ = w.set_focus();
    }
}
fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().with_handler(|app, _, event| {
            if event.state() == ShortcutState::Pressed { show_main(app); }
        }).build())
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            app.manage(Store::new(dir.join("deck.json")));
            app.manage(Mutex::new(Monitor::new()));
            let show = MenuItem::with_id(app, "show", "Abrir DevDeck", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Encerrar DevDeck", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show,&quit])?;
            let mut tray = TrayIconBuilder::new().menu(&menu).tooltip("DevDeck").title("Deck")
                .on_menu_event(|app,event| match event.id.as_ref() {
                    "show" => show_main(app), "quit" => app.exit(0), _ => {}
                });
            if let Some(icon) = app.default_window_icon() { tray = tray.icon(icon.clone()); }
            tray.build(app)?;
            if let Err(e) = app.global_shortcut().register(Shortcut::new(Some(Modifiers::SUPER | Modifiers::SHIFT), Code::KeyD)) {
                eprintln!("Global shortcut unavailable: {e}");
            }
            Ok(())
        })
        .on_window_event(|window,event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close(); let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![load_deck,save_deck,snapshot,native::inspect_project,native::open_project,native::probe_endpoint])
        .run(tauri::generate_context!()).expect("DevDeck runtime failed");
}