//! 插件配置管理：查询 + 激活 + 自定义插件 + 根目录切换

use std::sync::{Arc, Mutex};
use std::path::PathBuf;
use crate::{server, config, plugins};

// ========== 内部辅助 ==========

/// 重新扫描插件目录并重建运行时配置
pub(super) fn rescan_and_rebuild(
    guard: &mut server::ServerState,
    state: &plugins::PluginsState,
) -> Result<(), String> {
    let builtin_dir = crate::paths::builtin_plugins_dir()?;
    let user_dir = crate::paths::resolve_plugins_dir(guard.app_config.plugins_folder.as_deref())?;
    guard.plugins_config = plugins::scan_and_build_config(&builtin_dir, &user_dir, state);
    Ok(())
}

// ========== 插件配置查询 ==========

#[tauri::command]
pub fn get_plugins_config(
    state: tauri::State<'_, Arc<Mutex<server::ServerState>>>,
) -> Result<plugins::PluginsConfig, String> {
    let guard = state.lock().map_err(|e| e.to_string())?;
    Ok(guard.plugins_config.clone())
}

#[tauri::command]
pub fn get_plugins_dir(
    state: tauri::State<'_, Arc<Mutex<server::ServerState>>>,
) -> Result<String, String> {
    let guard = state.lock().map_err(|e| e.to_string())?;
    let dir = crate::paths::resolve_plugins_dir(guard.app_config.plugins_folder.as_deref())?;
    Ok(dir.to_string_lossy().replace('\\', "/"))
}

// ========== 激活 / 浏览器默认切换 ==========

#[tauri::command]
pub fn set_plugin_browser_default(
    state: tauri::State<'_, Arc<Mutex<server::ServerState>>>,
    ext: String,
) -> Result<String, String> {
    let arc_state = Arc::clone(state.inner());
    let mut guard = state.lock().map_err(|e| e.to_string())?;
    guard.plugins_config.set_browser_default(&ext)?;
    let mut plugins_state = plugins::load_plugins_state().unwrap_or_default();
    plugins_state.clear_active(&ext);
    plugins::save_plugins_state(&plugins_state)?;
    let was_running = guard.cancel_token.is_some();
    drop(guard);
    if was_running {
        if let Err(e) = server::restart_server(&arc_state) {
            return Ok(format!("__RESTART_FAILED__{}", e));
        }
    }
    Ok("__OK__".to_string())
}

#[tauri::command]
pub fn activate_plugin_handler(
    state: tauri::State<'_, Arc<Mutex<server::ServerState>>>,
    ext: String,
    handler_id: String,
) -> Result<String, String> {
    let arc_state = Arc::clone(state.inner());
    let mut guard = state.lock().map_err(|e| e.to_string())?;
    guard.plugins_config.activate_handler(&ext, &handler_id)?;
    let mut plugins_state = plugins::load_plugins_state().unwrap_or_default();
    plugins_state.set_active(&ext, &handler_id);
    plugins::save_plugins_state(&plugins_state)?;
    let was_running = guard.cancel_token.is_some();
    drop(guard);
    if was_running {
        if let Err(e) = server::restart_server(&arc_state) {
            return Ok(format!("__RESTART_FAILED__{}", e));
        }
    }
    Ok("__OK__".to_string())
}

// ========== 自定义插件 ==========

#[tauri::command]
pub fn add_custom_plugin(
    state: tauri::State<'_, Arc<Mutex<server::ServerState>>>,
    ext: String,
    folder_path: String,
) -> Result<String, String> {
    let arc_state = Arc::clone(state.inner());

    let plugins_root = {
        let guard = state.lock().map_err(|e| e.to_string())?;
        crate::paths::resolve_plugins_dir(guard.app_config.plugins_folder.as_deref())?
    };

    let user_path_raw = PathBuf::from(&folder_path);
    let user_path = if user_path_raw.is_absolute() {
        user_path_raw
    } else {
        plugins_root.join(&user_path_raw)
    };

    let plugins_root_canonical = plugins_root
        .canonicalize()
        .unwrap_or_else(|_| plugins_root.clone());
    let user_path_canonical = user_path
        .canonicalize()
        .map_err(|_| format!("目录不存在 / Directory not found: {}", folder_path))?;

    if user_path_canonical.parent() != Some(plugins_root_canonical.as_path()) {
        return Err(format!(
            "插件目录必须是插件根目录的直接子目录 / Plugin directory must be a direct subdirectory of the plugins root."
        ));
    }

    let index_html = user_path_canonical.join("index.html");
    if !index_html.exists() {
        return Err(format!("插件目录缺少 index.html / Missing index.html in plugin directory: {}", index_html.display()));
    }

    let folder_name = user_path_canonical
        .file_name()
        .ok_or_else(|| "无法提取目录名 / Cannot extract directory name".to_string())?
        .to_string_lossy()
        .to_string();

    let ext_lower = ext.to_lowercase();
    let plugin_meta = plugins::PluginMeta {
        id: folder_name.clone(),
        name: format!("自定义 {}", ext_lower),
        version: "1.0.0".to_string(),
        description: format!("本地自定义插件，支持 .{} 格式文件预览", ext_lower),
        extensions: vec![ext_lower],
        url_template: "/plugins-external/{pluginId}/?path={publicPath}".to_string(),
        homepage: String::new(),
        download_sources: vec![],
        sha256: String::new(),
        archive_format: String::new(),
        size_bytes: 0,
        published_at: String::new(),
    };

    let plugin_json_path = user_path_canonical.join("plugin.json");
    let json_str = serde_json::to_string_pretty(&plugin_meta)
        .map_err(|e| format!("序列化 plugin.json 失败 / Failed to serialize plugin.json: {}", e))?;
    std::fs::write(&plugin_json_path, &json_str)
        .map_err(|e| format!("写入 plugin.json 失败 / Failed to write plugin.json: {}", e))?;
    println!("📝 自定义插件 plugin.json 已生成 -> {}", plugin_json_path.display());

    let mut guard = state.lock().map_err(|e| e.to_string())?;
    guard.plugins_config.add_custom_handler(&ext, &folder_name)?;

    let mut plugins_state = plugins::load_plugins_state().unwrap_or_default();
    plugins_state.set_active(&ext, &folder_name);
    plugins::save_plugins_state(&plugins_state)?;

    let was_running = guard.cancel_token.is_some();
    drop(guard);
    if was_running {
        if let Err(e) = server::restart_server(&arc_state) {
            return Ok(format!("__RESTART_FAILED__{}", e));
        }
    }
    Ok("__OK__".to_string())
}

#[tauri::command]
pub fn remove_custom_plugin(
    state: tauri::State<'_, Arc<Mutex<server::ServerState>>>,
    ext: String,
    folder_path: String,
) -> Result<String, String> {
    let arc_state = Arc::clone(state.inner());

    let plugins_root = {
        let guard = state.lock().map_err(|e| e.to_string())?;
        crate::paths::resolve_plugins_dir(guard.app_config.plugins_folder.as_deref())?
    };

    let user_path_raw = PathBuf::from(&folder_path);
    let user_path = if user_path_raw.is_absolute() {
        user_path_raw
    } else {
        plugins_root.join(&user_path_raw)
    };

    let folder_name = user_path
        .file_name()
        .ok_or_else(|| "无法从路径中提取目录名 / Cannot extract directory name from path".to_string())?
        .to_string_lossy()
        .to_string();

    let plugins_root_canonical = plugins_root
        .canonicalize()
        .unwrap_or_else(|_| plugins_root.clone());
    let user_path_canonical = user_path
        .canonicalize()
        .map_err(|_| format!("目录不存在 / Directory not found: {}", folder_path))?;

    if user_path_canonical.parent() != Some(plugins_root_canonical.as_path()) {
        return Err(format!(
            "只能删除插件根目录下的直接子目录 / Can only delete a direct subdirectory under the plugins root."
        ));
    }

    let mut guard = state.lock().map_err(|e| e.to_string())?;
    guard.plugins_config.remove_custom_handler(&ext, &folder_name)?;

    let mut plugins_state = plugins::load_plugins_state().unwrap_or_default();
    plugins_state.active_handlers.retain(|_, v| v != &folder_name);
    plugins_state.clear_active(&ext);
    plugins::save_plugins_state(&plugins_state)?;

    if user_path.exists() {
        std::fs::remove_dir_all(&user_path)
            .map_err(|e| format!("删除插件目录失败 / Failed to delete plugin directory: {}", e))?;
        println!("🗑️ 自定义插件目录已删除 -> {}", user_path.display());
    }

    let was_running = guard.cancel_token.is_some();
    drop(guard);
    if was_running {
        if let Err(e) = server::restart_server(&arc_state) {
            return Ok(format!("__RESTART_FAILED__{}", e));
        }
    }
    Ok("__OK__".to_string())
}

// ========== 插件根目录 ==========

#[tauri::command]
pub fn set_plugins_folder(
    state: tauri::State<'_, Arc<Mutex<server::ServerState>>>,
    folder_path: String,
) -> Result<String, String> {
    let arc_state = Arc::clone(state.inner());
    let path = config::get_default_config_path().map_err(|e| e.to_string())?;

    let pf = PathBuf::from(&folder_path);
    if !pf.is_absolute() {
        return Err("插件目录必须使用绝对路径 / Plugin directory must be an absolute path".to_string());
    }
    if !pf.exists() {
        std::fs::create_dir_all(&pf)
            .map_err(|e| format!("创建插件目录失败 / Failed to create plugin directory: {} ({})", folder_path, e))?;
    }

    let mut current_config = config::load_config(Some(path.to_string_lossy().as_ref()))?;
    current_config.plugins_folder = Some(pf.clone());
    config::save_config_to_path(&current_config, &path)?;

    let mut guard = state.lock().map_err(|e| e.to_string())?;
    guard.app_config.plugins_folder = Some(pf.clone());
    let plugins_state = plugins::load_plugins_state().unwrap_or_default();
    if let Err(e) = rescan_and_rebuild(&mut guard, &plugins_state) {
        eprintln!("⚠️ [set_plugins_folder] 重新扫描插件失败: {}", e);
        drop(guard);
        return Err(format!("重新扫描插件失败 / Rescan failed: {}", e));
    }
    println!("✅ [set_plugins_folder] 插件目录已切换: {}", pf.display());
    let was_running = guard.cancel_token.is_some();
    drop(guard);
    if was_running {
        if let Err(e) = server::restart_server(&arc_state) {
            return Ok(format!("__RESTART_FAILED__{}", e));
        }
    }
    Ok("__OK__".to_string())
}

#[tauri::command]
pub fn reset_plugins_folder(
    state: tauri::State<'_, Arc<Mutex<server::ServerState>>>,
) -> Result<String, String> {
    let arc_state = Arc::clone(state.inner());
    let path = config::get_default_config_path().map_err(|e| e.to_string())?;

    let mut current_config = config::load_config(Some(path.to_string_lossy().as_ref()))?;
    current_config.plugins_folder = None;
    config::save_config_to_path(&current_config, &path)?;

    let mut guard = state.lock().map_err(|e| e.to_string())?;
    guard.app_config.plugins_folder = None;
    let plugins_state = plugins::load_plugins_state().unwrap_or_default();
    if let Err(e) = rescan_and_rebuild(&mut guard, &plugins_state) {
        eprintln!("⚠️ [reset_plugins_folder] 重新扫描插件失败: {}", e);
        drop(guard);
        return Err(format!("重新扫描插件失败 / Rescan failed: {}", e));
    }
    let was_running = guard.cancel_token.is_some();
    drop(guard);
    if was_running {
        if let Err(e) = server::restart_server(&arc_state) {
            return Ok(format!("__RESTART_FAILED__{}", e));
        }
    }
    Ok("__OK__".to_string())
}

#[tauri::command]
pub fn open_plugins_folder(
    state: tauri::State<'_, Arc<Mutex<server::ServerState>>>,
) -> Result<(), String> {
    let dir = {
        let guard = state.lock().map_err(|e| e.to_string())?;
        crate::paths::resolve_plugins_dir(guard.app_config.plugins_folder.as_deref())?
    };
    open::that(&dir).map_err(|e| e.to_string())
}