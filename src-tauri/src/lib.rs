mod config;
mod paths;
mod plugins;
mod router;
mod server;
mod tray;
mod commands;

use std::sync::{Arc, Mutex};
use tauri::Manager;
use tauri_plugin_autostart::MacosLauncher;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // ⚠️ 务必放在所有 Tauri/WebKit 初始化之前！
    tray::apply_linux_rendering_fixes();

    let app_config = config::load_config(None).expect("加载配置失败");
    config::validate_config(&app_config).expect("配置验证失败");

    let app_root = paths::find_app_root().expect("无法定位应用资源根目录");
    let builtin_dir = paths::builtin_plugins_dir()
        .ok()
        .filter(|p| p.exists())
        .unwrap_or_else(|| app_root.join("public").join("plugins-buildin"));
    let user_dir = paths::resolve_plugins_dir(app_config.plugins_folder.as_deref())
        .expect("获取用户插件目录失败");
    let plugins_state = plugins::load_plugins_state().unwrap_or_default();
    let plugins_config = plugins::scan_and_build_config(&builtin_dir, &user_dir, &plugins_state);

    let server_state = Arc::new(Mutex::new(server::ServerState {
        cancel_token: None,
        app_config: app_config.clone(),
        plugins_config: plugins_config.clone(),
        last_error: None,
    }));

    tauri::Builder::default()
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec!["--hide-to-tray"]),
        ))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            // 第二实例启动 → 激活第一实例的主窗口
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.show();
                let _ = win.unminimize();
                let _ = win.set_focus();
            }
        }))
        .manage(server_state.clone())
        .setup(|app| {
            tray::setup_system_tray(app)?;

            // Rust 后端自动启动 HTTP 服务（不依赖前端 WebView，开机自启时可靠）
            let state = app.state::<Arc<Mutex<server::ServerState>>>();
            server::auto_start_server_if_needed(&state);

            let args: Vec<String> = std::env::args().collect();
            if args.contains(&"--hide-to-tray".to_string()) {
                // macOS 用 minimize() 代替 hide()，确保窗口可恢复
                tray::hide_to_tray(app.handle());
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::start_server,
            commands::stop_server,
            commands::show_window,
            commands::hide_window,
            commands::quit_app,
            commands::get_config,
            commands::save_config,
            commands::get_server_status,
            commands::get_version,
            commands::choose_folder,
            commands::get_plugins_config,
            commands::activate_plugin_handler,
            commands::set_plugin_browser_default,
            commands::add_custom_plugin,
            commands::remove_custom_plugin,
            commands::get_plugins_dir,
            commands::open_url,
            commands::set_plugins_folder,
            commands::reset_plugins_folder,
            commands::open_plugins_folder,
            commands::open_public_folder,
            commands::get_preferred_download_source,
            commands::set_preferred_download_source,
            commands::install_plugin_from_market,
            commands::fetch_plugins_index,
            commands::download_and_install_plugin,
            commands::cancel_plugin_download,
            commands::uninstall_plugin_command,
            commands::check_plugin_update_command,
            commands::get_plugins_install_status,
            commands::get_market_sources,
            commands::add_market_source,
            commands::remove_market_source,
            commands::set_preferred_market_source,
            commands::get_download_sources,
            commands::add_custom_download_source,
            commands::remove_custom_download_source,
            commands::reset_user_data_and_restart,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}