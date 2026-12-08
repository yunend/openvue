//! 插件市场：市场安装 + 索引获取 + 下载源偏好 + 市场源管理

use std::sync::{Arc, Mutex};
use crate::{server, plugins};
use super::plugins_config::rescan_and_rebuild;

// ========== 插件市场安装 ==========

/// 从插件市场安装一个插件（只生成 plugin.json，不下载实际文件）
#[tauri::command]
pub fn install_plugin_from_market(
    state: tauri::State<'_, Arc<Mutex<server::ServerState>>>,
    plugin_json: serde_json::Value,
) -> Result<String, String> {
    let arc_state = Arc::clone(state.inner());

    let meta: plugins::PluginMeta = serde_json::from_value(plugin_json)
        .map_err(|e| format!("解析插件元信息失败 / Failed to parse plugin metadata: {}", e))?;

    let plugins_root = {
        let guard = state.lock().map_err(|e| e.to_string())?;
        crate::paths::resolve_plugins_dir(guard.app_config.plugins_folder.as_deref())?
    };

    let plugin_dir = plugins_root.join(&meta.id);
    if !plugin_dir.exists() {
        std::fs::create_dir_all(&plugin_dir)
            .map_err(|e| format!("创建插件目录失败 / Failed to create plugin directory: {}", e))?;
    }

    let plugin_json_path = plugin_dir.join("plugin.json");
    let json_str = serde_json::to_string_pretty(&meta)
        .map_err(|e| format!("序列化 plugin.json 失败 / Failed to serialize plugin.json: {}", e))?;
    std::fs::write(&plugin_json_path, &json_str)
        .map_err(|e| format!("写入 plugin.json 失败 / Failed to write plugin.json: {}", e))?;

    println!("📦 插件市场安装 [{}]: plugin.json 已生成 -> {}",
        meta.id, plugin_json_path.display());

    let mut guard = state.lock().map_err(|e| e.to_string())?;
    let plugins_state = plugins::load_plugins_state().unwrap_or_default();
    let _ = rescan_and_rebuild(&mut guard, &plugins_state);
    let was_running = guard.cancel_token.is_some();
    drop(guard);
    if was_running {
        if let Err(e) = server::restart_server(&arc_state) {
            return Ok(format!("__RESTART_FAILED__{}", e));
        }
    }
    Ok("__OK__".to_string())
}

// ========== 插件市场索引获取 ==========

/// 从远程 URL 获取插件市场索引（后端请求，无 CORS 限制）
#[tauri::command]
pub async fn fetch_plugins_index(url: String) -> Result<serde_json::Value, String> {
    let url_clean = url.trim().replace('\\', "/").trim().to_string();
    let parsed_url = reqwest::Url::parse(&url_clean).map_err(|e| {
        format!("URL 格式错误 / Invalid URL: {} (原始: {:?})", e, url)
    })?;
    let scheme = parsed_url.scheme();
    if scheme != "http" && scheme != "https" {
        return Err(format!("URL 协议不支持 / Unsupported scheme: {} (仅支持 http/https)", scheme));
    }
    let host = parsed_url.host_str().unwrap_or("<unknown>").to_string();

    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Safari/537.36")
        .connect_timeout(std::time::Duration::from_secs(10))
        .timeout(std::time::Duration::from_secs(30))
        .redirect(reqwest::redirect::Policy::limited(10))
        .build()
        .map_err(|e| format!("创建 HTTP 客户端失败 / Failed to create HTTP client: {} (host={})", e, host))?;

    let resp = client
        .get(parsed_url.clone())
        .header("Accept", "application/json, text/plain, */*")
        .header("Accept-Language", "zh-CN,zh;q=0.9,en;q=0.8")
        .header("Referer", format!("https://{}/", host))
        .send()
        .await
        .map_err(|e| {
            if e.is_connect() {
                format!("无法连接到服务器 / Connection failed (host={}): {}", host, e)
            } else if e.is_timeout() {
                format!("请求超时 / Request timeout (host={}): {}", host, e)
            } else if e.is_builder() {
                format!(
                    "请求构建失败 / Builder error (host={}, scheme={}, url={}): {}",
                    host, scheme, url_clean, e
                )
            } else if e.is_redirect() {
                format!("重定向次数过多 / Too many redirects (host={}): {}", host, e)
            } else {
                format!("网络请求失败 / Network error (host={}): {}", host, e)
            }
        })?;

    let final_url = resp.url().to_string();
    let status = resp.status();

    if !status.is_success() {
        return Err(format!(
            "HTTP {} / HTTP {} (final URL: {})",
            status, status, final_url
        ));
    }

    let text = resp.text().await.map_err(|e| {
        format!("读取响应体失败 / Failed to read response: {}", e)
    })?;

    let json: serde_json::Value = serde_json::from_str(&text).map_err(|e| {
        format!(
            "解析 JSON 失败 / Failed to parse JSON: {} (URL: {}, 响应前200字符: {:?})",
            e, url, &text.chars().take(200).collect::<String>()
        )
    })?;

    Ok(json)
}

// ========== 下载源偏好 ==========

#[tauri::command]
pub fn get_preferred_download_source(
    _state: tauri::State<'_, Arc<Mutex<server::ServerState>>>,
) -> Result<Option<String>, String> {
    let ps = plugins::load_plugins_state()?;
    Ok(ps.preferred_download_source_label)
}

#[tauri::command]
pub fn set_preferred_download_source(
    _state: tauri::State<'_, Arc<Mutex<server::ServerState>>>,
    label: String,
) -> Result<String, String> {
    println!("🖱️ set_preferred_download_source called with label='{}'", label);
    let mut ps = plugins::load_plugins_state()?;
    println!("   当前 preferred: {:?}", ps.preferred_download_source_label);
    ps.preferred_download_source_label = if label.is_empty() {
        None
    } else {
        Some(label.clone())
    };
    plugins::save_plugins_state(&ps)?;
    println!("✅ set_preferred_download_source saved: {:?}", ps.preferred_download_source_label);
    Ok("__OK__".to_string())
}

// ========== 插件市场源管理 ==========

#[tauri::command]
pub fn get_market_sources(
    _state: tauri::State<'_, Arc<Mutex<server::ServerState>>>,
) -> Result<serde_json::Value, String> {
    let ps = plugins::load_plugins_state()?;
    Ok(serde_json::json!({
        "sources": ps.market_sources,
        "preferredId": ps.preferred_market_source_id,
    }))
}

// ========== 自定义下载源管理 ==========

#[tauri::command]
pub fn get_download_sources(
    _state: tauri::State<'_, Arc<Mutex<server::ServerState>>>,
) -> Result<serde_json::Value, String> {
    let ps = plugins::load_plugins_state()?;
    // 去重：同 label 只保留一个
    let mut seen = std::collections::HashSet::new();
    let mut sources: Vec<_> = ps.custom_download_sources
        .into_iter()
        .filter(|s| seen.insert(s.label.clone()))
        .collect();
    sources.sort_by(|a, b| a.priority.cmp(&b.priority));
    if sources.len() != seen.len() {
        println!("  ⚠️ get_download_sources 去重: {} → {}", seen.len(), sources.len());
    }
    Ok(serde_json::json!({
        "sources": sources,
        "preferredLabel": ps.preferred_download_source_label,
    }))
}

#[tauri::command]
pub fn add_custom_download_source(
    _state: tauri::State<'_, Arc<Mutex<server::ServerState>>>,
    label: String,
    url: String,
) -> Result<serde_json::Value, String> {
    if label.trim().is_empty() {
        return Err("标签不能为空".to_string());
    }
    if url.trim().is_empty() {
        return Err("URL 不能为空".to_string());
    }

    let mut ps = plugins::load_plugins_state()?;

    // 同 label → 覆盖 url
    if let Some(existing) = ps.custom_download_sources.iter_mut().find(|s| s.label == label) {
        existing.url = url;
    } else {
        ps.custom_download_sources.push(plugins::DownloadSource {
            label: label.clone(),
            url,
            priority: 99,
            builtin: false,
        });
    }
    plugins::save_plugins_state(&ps)?;

    Ok(serde_json::json!({
        "sources": ps.custom_download_sources,
        "preferredLabel": ps.preferred_download_source_label,
    }))
}

#[tauri::command]
pub fn remove_custom_download_source(
    _state: tauri::State<'_, Arc<Mutex<server::ServerState>>>,
    label: String,
) -> Result<serde_json::Value, String> {
    let mut ps = plugins::load_plugins_state()?;

    let source = ps.custom_download_sources.iter().find(|s| s.label == label)
        .ok_or_else(|| format!("未找到下载源: {}", label))?;
    if source.builtin {
        return Err("内置下载源不可删除".to_string());
    }

    ps.custom_download_sources.retain(|s| s.label != label);

    if ps.preferred_download_source_label.as_deref() == Some(label.as_str()) {
        ps.preferred_download_source_label = None;
    }

    plugins::save_plugins_state(&ps)?;

    Ok(serde_json::json!({
        "sources": ps.custom_download_sources,
        "preferredLabel": ps.preferred_download_source_label,
    }))
}

#[tauri::command]
pub fn add_market_source(
    _state: tauri::State<'_, Arc<Mutex<server::ServerState>>>,
    label: String,
    url: String,
) -> Result<serde_json::Value, String> {
    if label.trim().is_empty() {
        return Err("名称不能为空".to_string());
    }
    if url.trim().is_empty() {
        return Err("URL 不能为空".to_string());
    }

    let mut ps = plugins::load_plugins_state()?;

    if ps.market_sources.iter().any(|s| s.label == label) {
        return Err(format!("已存在同名市场源: {}", label));
    }
    if ps.market_sources.iter().any(|s| s.url == url) {
        return Err("该 URL 已在列表中".to_string());
    }

    let id = format!("custom-{}", std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0));

    let source = plugins::MarketSource {
        id,
        label,
        url,
        builtin: false,
    };
    ps.market_sources.push(source);
    plugins::save_plugins_state(&ps)?;

    Ok(serde_json::json!({
        "sources": ps.market_sources,
        "preferredId": ps.preferred_market_source_id,
    }))
}

#[tauri::command]
pub fn remove_market_source(
    _state: tauri::State<'_, Arc<Mutex<server::ServerState>>>,
    id: String,
) -> Result<serde_json::Value, String> {
    let mut ps = plugins::load_plugins_state()?;

    let source = ps.market_sources.iter().find(|s| &s.id == &id)
        .ok_or_else(|| format!("未找到市场源: {}", id))?;
    if source.builtin {
        return Err("内置市场源不可删除".to_string());
    }

    ps.market_sources.retain(|s| s.id != id);

    if ps.preferred_market_source_id.as_deref() == Some(id.as_str()) {
        ps.preferred_market_source_id = None;
    }

    plugins::save_plugins_state(&ps)?;

    Ok(serde_json::json!({
        "sources": ps.market_sources,
        "preferredId": ps.preferred_market_source_id,
    }))
}

#[tauri::command]
pub fn set_preferred_market_source(
    _state: tauri::State<'_, Arc<Mutex<server::ServerState>>>,
    id: String,
) -> Result<serde_json::Value, String> {
    let mut ps = plugins::load_plugins_state()?;

    if !ps.market_sources.iter().any(|s| s.id == id) {
        return Err(format!("未找到市场源: {}", id));
    }

    ps.preferred_market_source_id = if id.is_empty() { None } else { Some(id) };
    plugins::save_plugins_state(&ps)?;

    Ok(serde_json::json!({
        "sources": ps.market_sources,
        "preferredId": ps.preferred_market_source_id,
    }))
}