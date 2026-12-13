//! 配置管理命令

use std::sync::{Arc, Mutex};
use std::path::PathBuf;
use crate::{server, config};

#[tauri::command]
pub fn get_config(state: tauri::State<'_, Arc<Mutex<server::ServerState>>>) -> Result<serde_json::Value, String> {
    let state = state.lock().map_err(|e| e.to_string())?;
    let plugins_folder = state.app_config.plugins_folder
        .as_ref()
        .map(|p| p.to_string_lossy().replace('\\', "/"));
    let effective_plugins_dir = crate::paths::resolve_plugins_dir(state.app_config.plugins_folder.as_deref())
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .unwrap_or_default();
    // 如果 public_folder 等于用户默认目录，则对外返回 null 表示"未自定义"
    let default_public_dir = crate::paths::user_public_dir().ok();
    let public_is_custom = default_public_dir
        .map(|def| state.app_config.public_folder != def)
        .unwrap_or(true);
    let public_folder_out = if public_is_custom {
        Some(state.app_config.public_folder.to_string_lossy().replace('\\', "/"))
    } else {
        None
    };
    let effective_public_dir = crate::paths::resolve_public_dir(Some(state.app_config.public_folder.as_path()))
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .unwrap_or_default();
    Ok(serde_json::json!({
        "port": state.app_config.port,
        "publicFolder": public_folder_out,
        "effectivePublicDir": effective_public_dir,
        "enableUpload": state.app_config.enable_upload,
        "enableCORS": state.app_config.enable_cors,
        "pluginsFolder": plugins_folder,
        "effectivePluginsDir": effective_plugins_dir,
    }))
}

#[tauri::command]
pub fn save_config(
    state: tauri::State<'_, Arc<Mutex<server::ServerState>>>,
    port: u16,
    public_folder: Option<String>,
    enable_upload: bool,
    enable_cors: bool,
) -> Result<String, String> {
    let arc_state = Arc::clone(state.inner());
    if port == 0 {
        return Err("端口号不能为 0 / Port number cannot be 0".to_string());
    }

    // 统一使用 resolve_public_dir 解析：绝对路径直接用，空/相对路径回退用户目录
    let public_path = public_folder
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from);
    let abs_public_path = crate::paths::resolve_public_dir(public_path.as_deref())?;

    let existing_plugins_folder = state.lock()
        .map_err(|e| e.to_string())?
        .app_config
        .plugins_folder
        .clone();

    let new_config = config::AppConfig {
        port,
        public_folder: abs_public_path.clone(),
        enable_upload,
        enable_cors,
        plugins_folder: existing_plugins_folder,
    };

    let path = config::get_default_config_path().map_err(|e| e.to_string())?;
    config::save_config_to_path(&new_config, &path).map_err(|e| e.to_string())?;

    let mut state = state.lock().map_err(|e| e.to_string())?;
    state.app_config.port = port;
    state.app_config.public_folder = abs_public_path;
    state.app_config.enable_upload = enable_upload;
    state.app_config.enable_cors = enable_cors;

    let was_running = state.cancel_token.is_some();
    drop(state);

    if was_running {
        if let Err(e) = server::restart_server(&arc_state) {
            return Ok(format!("__RESTART_FAILED__{}", e));
        }
    }

    Ok("__OK__".to_string())
}

#[tauri::command]
pub fn open_public_folder(
    state: tauri::State<'_, Arc<Mutex<server::ServerState>>>,
) -> Result<(), String> {
    let dir = {
        let guard = state.lock().map_err(|e| e.to_string())?;
        crate::paths::resolve_public_dir(Some(guard.app_config.public_folder.as_path()))?
    };
    open::that(&dir).map_err(|e| e.to_string())
}