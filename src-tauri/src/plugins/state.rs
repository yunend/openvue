//! plugins_state.json 读写

use std::path::Path;

use super::types::{default_download_sources, DownloadSource, PluginsState};

/// 确保内置下载源始终是最新的（新增/修正 label 等）
/// 返回是否有变更（用于决定是否需要保存）
pub fn ensure_default_download_sources(state: &mut PluginsState) -> bool {
    // 直接调用函数！PluginsState::default() 对 Vec 字段返回空 Vec
    let all_defaults = default_download_sources();
    let builtin_defaults: Vec<DownloadSource> = all_defaults
        .iter()
        .filter(|s| s.builtin)
        .cloned()
        .collect();

    let mut changed = false;

    // 移除旧的内置源（builtin=true 但 label 已过时的）
    state.custom_download_sources.retain(|s| {
        if s.builtin {
            let is_old = !builtin_defaults.iter().any(|d| d.label == s.label);
            if is_old {
                println!("🔄 移除过时的内置下载源: {}", s.label);
                changed = true;
                return false;
            }
        }
        true
    });

    // 添加缺失的内置源
    for default_src in &builtin_defaults {
        if !state.custom_download_sources.iter().any(|s| s.label == default_src.label) {
            println!("➕ 添加缺失的内置下载源: {}", default_src.label);
            state.custom_download_sources.push(default_src.clone());
            changed = true;
        }
    }

    if changed {
        println!("🔧 内置下载源列表已迁移更新");
    }
    changed
}

/// 加载 plugins_state.json（不存在时返回默认空状态）
pub fn load_plugins_state() -> Result<PluginsState, String> {
    let path = crate::paths::plugins_state_path()?;
    let mut state = if !path.exists() {
        PluginsState::default()
    } else {
        let content =
            std::fs::read_to_string(&path).map_err(|e| format!("读取 plugins_state.json 失败: {}", e))?;
        let state: PluginsState = serde_json::from_str(&content)
            .map_err(|e| format!("解析 plugins_state.json 失败: {}", e))?;
        state
    };
    
    // 迁移内置源
    let changed = ensure_default_download_sources(&mut state);
    if changed {
        // 迁移结果必须立即持久化！
        save_plugins_state_to_path(&state, &path)?;
        println!("💾 迁移后的 plugins_state.json 已保存");
    }
    
    Ok(state)
}

/// 保存 plugins_state.json 到默认路径
pub fn save_plugins_state(state: &PluginsState) -> Result<(), String> {
    let path = crate::paths::plugins_state_path()?;
    save_plugins_state_to_path(state, &path)
}

/// 保存 plugins_state.json 到指定路径
pub fn save_plugins_state_to_path(state: &PluginsState, path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.exists() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("创建 plugins_state 目录失败: {}", e))?;
        }
    }
    let json = serde_json::to_string_pretty(state)
        .map_err(|e| format!("序列化 plugins_state.json 失败: {}", e))?;
    std::fs::write(path, json).map_err(|e| format!("写入 plugins_state.json 失败: {}", e))?;
    println!(
        "💾 plugins_state.json 已保存（{} 个激活选择）",
        state.active_handlers.len()
    );
    Ok(())
}