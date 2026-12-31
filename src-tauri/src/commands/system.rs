//! 系统 / 工具命令

use std::path::{Path, PathBuf};
use std::cell::RefCell;

#[tauri::command]
pub fn get_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[tauri::command]
pub async fn choose_folder(
    app: tauri::AppHandle,
    initial_dir: Option<String>,
    title: Option<String>,
) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;

    let (tx, rx) = tokio::sync::oneshot::channel::<Option<PathBuf>>();
    let tx_cell = RefCell::new(Some(tx));

    let mut builder = app.dialog().file();
    let dialog_title = title.unwrap_or_else(|| "选择文件夹".to_string());
    builder = builder.set_title(&dialog_title);

    if let Some(dir_str) = initial_dir {
        let raw = PathBuf::from(&dir_str);
        let resolved = if raw.is_absolute() {
            raw.clone()
        } else {
            std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")).join(&raw)
        };
        let exists = resolved.exists();
        let canonical_raw = resolved.canonicalize().unwrap_or_else(|_| resolved.clone());
        let canonical = normalize_path_for_dialog(&canonical_raw);
        if exists {
            builder = builder.set_directory(&canonical);
        }
    }

    builder.pick_folder(move |fp_opt| {
        let path_opt: Option<PathBuf> = fp_opt.and_then(|fp| {
            fp.as_path().map(|p: &Path| p.to_path_buf())
        });
        if let Some(tx) = tx_cell.borrow_mut().take() {
            let _ = tx.send(path_opt);
        }
    });

    let result = rx.await.map_err(|e| format!("等待对话框失败 / Dialog await failed: {}", e))?;

    match result {
        Some(pb) => Ok(Some(pb.to_string_lossy().replace('\\', "/"))),
        None => Ok(None)
    }
}

#[tauri::command]
pub async fn open_url(url: String) -> Result<(), String> {
    open::that(&url).map_err(|e| e.to_string())
}

/// 清理 Windows canonicalize 产生的 \\?\ UNC 前缀
fn normalize_path_for_dialog(p: &Path) -> PathBuf {
    let s = p.to_string_lossy().to_string();
    let cleaned = if let Some(rest) = s.strip_prefix(r"\\?\") {
        rest.to_string()
    } else if let Some(rest) = s.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{}", rest)
    } else {
        s
    };
    PathBuf::from(cleaned)
}

/// 重置用户数据并重启整个应用
///
/// 删除用户配置目录下的配置类文件、用户插件文件夹与用户文件目录：
///   - config.json（应用配置）
///   - plugins_state.json（插件激活状态）
///   - assistant_messages.json（助手便签）
///   - plugins/（用户自定义插件目录）
///   - public/（用户文件数据，一并删除）
///
/// 删除完成后调用 app.restart() 终止当前进程并重新启动 exe，
/// 新进程启动时 config.rs::load_config 会从资源模板重新复制默认配置。
#[tauri::command]
pub fn reset_user_data_and_restart(app: tauri::AppHandle) -> Result<(), String> {
    let user_dir = crate::paths::user_config_dir().map_err(|e| e.to_string())?;

    // 1) 删除配置类文件
    for name in ["config.json", "plugins_state.json", "assistant_messages.json"] {
        let p = user_dir.join(name);
        if p.exists() {
            std::fs::remove_file(&p)
                .map_err(|e| format!("删除 {} 失败: {}", name, e))?;
        }
    }

    // 2) 删除用户插件文件夹（递归）
    let plugins_dir = user_dir.join("plugins");
    if plugins_dir.exists() {
        std::fs::remove_dir_all(&plugins_dir)
            .map_err(|e| format!("删除用户插件文件夹失败: {}", e))?;
    }

    // 3) 删除 public/ 用户文件目录（递归）—— 重置为出厂状态，不再保留用户文件
    let public_dir = user_dir.join("public");
    if public_dir.exists() {
        std::fs::remove_dir_all(&public_dir)
            .map_err(|e| format!("删除 public 文件目录失败: {}", e))?;
    }

    // 4) 重启整个应用进程（delete 已完成，restart 会终止当前进程）
    app.restart();
    Ok(())
}