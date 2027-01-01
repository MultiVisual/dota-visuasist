mod commands;
mod core;
mod data;
mod gsi;
mod images;
mod notify;
mod overlay;
mod screen;

use std::sync::atomic::AtomicBool;
use std::sync::Mutex;

use tauri::{LogicalSize, Manager};

use crate::data::api::Api;
use crate::data::cache::Cache;
use crate::data::configs;
use crate::data::error::DataError;
use crate::data::profile::Store;

pub struct AppState {
    api: Api,
    cache: Cache,
    store: Store,
    /// `%AppData%\MultiVisuals\DotaVisuAsist`: settings, configs, rules and pools.
    folder: std::path::PathBuf,
    /// Hero portraits prepared for screen recognition.
    templates: tokio::sync::OnceCell<Vec<core::vision::Template>>,
    /// Size and maximized flag to restore when compact mode is turned off.
    loader: AtomicBool,
    normal_size: Mutex<Option<(LogicalSize<f64>, bool)>>,
}

/// Falls back to a memory cache so a locked or damaged file never blocks startup.
fn open_cache(folder: &std::path::Path) -> Result<Cache, DataError> {
    let on_disk = std::fs::create_dir_all(folder)
        .ok()
        .and_then(|()| Cache::open(&folder.join("cache.sqlite")).ok());
    match on_disk {
        Some(cache) => Ok(cache),
        None => {
            eprintln!("cache file unavailable, using memory cache");
            Cache::in_memory()
        }
    }
}

pub fn run() {
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .on_window_event(|window, event| {
            // The hidden notification window must not keep the app running.
            if window.label() == "main"
                && matches!(event, tauri::WindowEvent::CloseRequested { .. })
            {
                window.app_handle().exit(0);
            }
        })
        .setup(|app| {
            gsi::start(app.handle().clone());
            overlay::register_keys(app.handle());
            test_image_mode(app.handle());
            let folder = configs::folder(&app.path().data_dir()?);
            configs::import_old(&app.path().app_data_dir()?, &folder);
            let store = Store::new(folder.clone());
            store.ensure_rules_file();
            let state = AppState {
                store,
                templates: Default::default(),
                api: Api::new()?,
                cache: open_cache(&folder)?,
                folder,
                normal_size: Mutex::new(None),
                loader: AtomicBool::new(true),
            };
            app.manage(state);
            Ok(())
        })
        .register_asynchronous_uri_scheme_protocol("heroimg", |ctx, request, responder| {
            let app = ctx.app_handle().clone();
            tauri::async_runtime::spawn(async move {
                let state = app.state::<AppState>();
                responder.respond(images::respond(&state.api, &state.cache, request).await);
            });
        })
        .invoke_handler(tauri::generate_handler![
            commands::config::config_current,
            commands::config::config_keep,
            commands::config::config_list,
            commands::config::config_save,
            commands::config::config_read,
            commands::config::config_rename,
            commands::config::config_delete,
            commands::config::config_folder,
            commands::get_heroes,
            commands::get_patch,
            commands::set_window_mode,
            commands::open_program,
            commands::links::open_link,
            commands::links::greet,
            commands::draft::recommend,
            commands::draft::get_profile,
            commands::draft::set_pool,
            commands::draft::get_rules_info,
            commands::draft::suggest_bans,
            commands::insight::counter_items,
            commands::insight::hero_build,
            commands::insight::get_patch_versions,
            commands::insight::get_tier_list,
            commands::insight::get_patch_notes,
            commands::insight::import_pool,
            commands::screen_scan::scan_screen,
            commands::screen_scan::save_capture,
            gsi::gsi_status,
            gsi::install_gsi,
            gsi::gsi_installed,
            notify::set_reminders,
            notify::game_view,
            commands::ingame::item_progress,
            commands::ingame::hero_guide,
            commands::ingame::hero_benchmarks,
            notify::reminder_keys,
            notify::test_reminder,
            overlay::set_overlay,
            overlay::set_overlay_options
        ])
        .run(tauri::generate_context!());
    if let Err(e) = result {
        eprintln!("failed to start: {e}");
        std::process::exit(1);
    }
}

/// `--test-image <file>` prints what is recognized in a screenshot and exits.
fn test_image_mode(app: &tauri::AppHandle) {
    let mut args = std::env::args_os().skip_while(|a| a != "--test-image");
    let Some(path) = args.nth(1).map(std::path::PathBuf::from) else {
        return;
    };
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        // The state is managed by the end of setup; give it that moment.
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        match commands::screen_scan::test_image(app.clone(), path).await {
            Ok(report) => println!("{report}"),
            Err(e) => eprintln!("{e:?}"),
        }
        app.exit(0);
    });
}
