mod crypto;
mod model;
mod relay;
mod runner;

use tauri::Manager;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            relay::show_main(app);
        }))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let state = relay::init_state(app.handle().clone())?;
            app.manage(state);
            relay::setup_tray(app)?;
            relay::spawn_poller(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            relay::get_snapshot,
            relay::refresh_now,
            relay::import_current_account,
            relay::add_account,
            relay::cancel_login,
            relay::switch_account,
            relay::switch_to_preferred,
            relay::remove_account,
            relay::rename_account,
            relay::reorder_accounts,
            relay::save_settings,
            relay::list_models,
            relay::apply_model,
            relay::set_paused,
            relay::dismiss_pending,
            relay::open_codex,
            relay::open_external,
            relay::open_data_dir,
            relay::quit_app,
            runner::start_task,
            runner::cancel_task,
            runner::get_job,
            runner::clear_jobs,
        ])
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let state = window.app_handle().state::<relay::AppState>();
                if !state.quit.load(std::sync::atomic::Ordering::SeqCst) {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running Codex Relay");
}
