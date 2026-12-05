//! 插件下载安装：完整下载流程 + 取消 + 卸载 + 更新检查 + 安装状态

use std::sync::{Arc, Mutex};
use std::sync::atomic::AtomicBool;
use std::collections::HashMap;
use std::sync::LazyLock;
use tauri::Emitter;
use crate::{server, plugins};
use crate::plugins::download::DownloadProgress;
use super::plugins_config::rescan_and_rebuild;

// 全局取消标志表
static DOWNLOAD_CANCEL_FLAGS: LazyLock<Mutex<HashMap<String, Arc<AtomicBool>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

// ========== 下载安装 ==========

#[tauri::command]
pub async fn download_and_install_plugin(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<Mutex<server::ServerState>>>,
    plugin_json: serde_json::Value,
) -> Result<String, String> {
    let meta: plugins::PluginMeta = serde_json::from_value(plugin_json)
        .map_err(|e| format!("解析插件元信息失败: {}", e))?;

    let pid = meta.id.clone();

    let plugins_root = {
        let guard = state.lock().map_err(|e| e.to_string())?;
        crate::paths::resolve_plugins_dir(guard.app_config.plugins_folder.as_deref())?
    };

    let cancel_flag = Arc::new(AtomicBool::new(false));
    {
        let mut flags = DOWNLOAD_CANCEL_FLAGS.lock().map_err(|e| e.to_string())?;
        flags.insert(pid.clone(), cancel_flag.clone());
    }

    let app_clone = app.clone();
    let progress: plugins::ProgressCallback = Arc::new(move |dp: DownloadProgress| {
        let _ = app_clone.emit("plugin-download-progress", &dp);
    });

    let plugins_state = plugins::load_plugins_state().unwrap_or_default();

    let result = plugins::install_plugin(
        &plugins_root,
        &meta,
        &plugins_state,
        progress.clone(),
        cancel_flag.clone(),
    )
    .await;

    {
        let mut flags = DOWNLOAD_CANCEL_FLAGS.lock().map_err(|e| e.to_string())?;
        flags.remove(&pid);
    }

    if let Err(e) = &result {
        let _ = app.emit("plugin-download-error", serde_json::json!({
            "pluginId": pid,
            "error": e,
        }));
        return Err(e.clone());
    }

    let arc_state = Arc::clone(state.inner());
    {
        let mut guard = state.lock().map_err(|e| e.to_string())?;
        let ps = plugins::load_plugins_state().unwrap_or_default();
        if let Err(e) = rescan_and_rebuild(&mut guard, &ps) {
            eprintln!("⚠️ rescan_and_rebuild 失败: {}", e);
        }
        let was_running = guard.cancel_token.is_some();
        drop(guard);
        if was_running {
            if let Err(e) = server::restart_server(&arc_state) {
                eprintln!("⚠️ server::restart_server 失败: {}", e);
            }
        }
    }

    Ok("__OK__".to_string())
}

/// 取消正在进行的插件下载
#[tauri::command]
pub fn cancel_plugin_download(plugin_id: String) -> Result<(), String> {
    let flags = DOWNLOAD_CANCEL_FLAGS.lock().map_err(|e| e.to_string())?;
    if let Some(flag) = flags.get(&plugin_id) {
        flag.store(true, std::sync::atomic::Ordering::Relaxed);
        println!("🛑 已请求取消插件 [{}] 的下载", plugin_id);
    }
    Ok(())
}

// ========== 卸载 ==========

#[tauri::command]
pub fn uninstall_plugin_command(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<Mutex<server::ServerState>>>,
    plugin_id: String,
) -> Result<String, String> {
    let arc_state = Arc::clone(state.inner());
    let plugins_root = {
        let guard = state.lock().map_err(|e| e.to_string())?;
        crate::paths::resolve_plugins_dir(guard.app_config.plugins_folder.as_deref())?
    };

    plugins::uninstall_plugin(&plugins_root, &plugin_id)?;

    {
        let mut guard = state.lock().map_err(|e| e.to_string())?;
        let ps = plugins::load_plugins_state().unwrap_or_default();
        let _ = rescan_and_rebuild(&mut guard, &ps);
        let was_running = guard.cancel_token.is_some();
        drop(guard);
        if was_running {
            let _ = server::restart_server(&arc_state);
        }
    }

    let _ = app.emit("plugin-uninstalled", serde_json::json!({
        "pluginId": plugin_id,
    }));

    Ok("__OK__".to_string())
}

// ========== 更新检查 ==========

#[tauri::command]
pub fn check_plugin_update_command(
    state: tauri::State<'_, Arc<Mutex<server::ServerState>>>,
    plugin_json: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let meta: plugins::PluginMeta = serde_json::from_value(plugin_json)
        .map_err(|e| format!("解析插件元信息失败: {}", e))?;

    let plugins_root = {
        let guard = state.lock().map_err(|e| e.to_string())?;
        crate::paths::resolve_plugins_dir(guard.app_config.plugins_folder.as_deref())?
    };

    let need_update = plugins::check_plugin_update(&plugins_root, &meta)?;
    let installed = plugins::is_plugin_installed(&plugins_root, &meta.id);

    Ok(serde_json::json!({
        "pluginId": meta.id,
        "needUpdate": need_update,
        "installed": installed,
        "remoteVersion": meta.version,
    }))
}

// ========== 安装状态批量查询 ==========

#[tauri::command]
pub fn get_plugins_install_status(
    state: tauri::State<'_, Arc<Mutex<server::ServerState>>>,
    plugin_ids: Vec<String>,
) -> Result<serde_json::Value, String> {
    let plugins_root = {
        let guard = state.lock().map_err(|e| e.to_string())?;
        crate::paths::resolve_plugins_dir(guard.app_config.plugins_folder.as_deref())?
    };
    let builtin_root = crate::paths::builtin_plugins_dir().ok();

    let mut statuses = serde_json::Map::new();
    for pid in &plugin_ids {
        let installed_user = plugins::is_plugin_installed(&plugins_root, pid);
        let installed_builtin = builtin_root
            .as_ref()
            .map(|r| plugins::is_plugin_installed(r, pid))
            .unwrap_or(false);
        let installed = installed_user || installed_builtin;

        let check_dir = if installed_user {
            plugins_root.clone()
        } else if installed_builtin {
            builtin_root.clone().unwrap()
        } else {
            plugins_root.clone()
        };

        let (version, sha256, published_at) = if installed {
            let json_path = plugins::installed_plugin_json_path(&check_dir, pid);
            std::fs::read_to_string(&json_path)
                .ok()
                .and_then(|s| serde_json::from_str::<plugins::PluginMeta>(&s).ok())
                .map(|m| (m.version, m.sha256, m.published_at))
                .unwrap_or_default()
        } else {
            (String::new(), String::new(), String::new())
        };

        statuses.insert(pid.clone(), serde_json::json!({
            "installed": installed,
            "version": version,
            "sha256": sha256,
            "publishedAt": published_at,
        }));
    }

    Ok(serde_json::Value::Object(statuses))
}