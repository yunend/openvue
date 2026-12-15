//! 插件模块所有数据结构定义

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

// ========== 插件来源 ==========

/// 插件来源：内置（dist-web/plugins/）或用户自定义（可写插件目录）
#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PluginSource {
    Builtin,
    Custom,
}

impl Default for PluginSource {
    fn default() -> Self {
        PluginSource::Builtin
    }
}

impl PluginSource {
    /// 用于生成 handler_id 的后缀
    pub fn to_handler_suffix(&self) -> &str {
        match self {
            PluginSource::Builtin => "builtin",
            PluginSource::Custom => "custom",
        }
    }
}

// ========== 运行时配置类型 ==========

/// 单个扩展名的一个处理器
#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ExtensionHandler {
    pub handler_id: String,
    #[serde(rename = "pluginId", alias = "plugin_id", default)]
    pub plugin_id: Option<String>,
    #[serde(rename = "urlTemplate", alias = "url_template", default)]
    pub url_template: Option<String>,
    pub description: String,
    pub name: String,
    #[serde(default)]
    pub source: PluginSource,
}

/// 单个扩展名配置：多个备选处理器 + 当前激活的 handler_id
#[derive(Debug, Deserialize, Serialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct ExtensionConfig {
    pub handlers: Vec<ExtensionHandler>,
    #[serde(default)]
    pub active_handler_id: Option<String>,
}

/// 运行时聚合的插件配置（由扫描 plugin.json 目录生成）
#[derive(Debug, Deserialize, Serialize, Clone, Default)]
pub struct PluginsConfig {
    pub extensions: BTreeMap<String, ExtensionConfig>,
}

// ========== plugin.json 元信息 ==========

/// 下载源定义
#[derive(Debug, Deserialize, Serialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct DownloadSource {
    /// 标签，如 "GitHub Release" / "Gitee Release"
    pub label: String,
    /// 下载 URL
    pub url: String,
    /// 优先级（数值越小越优先）
    #[serde(default)]
    pub priority: u32,
    /// 是否内置（不可删除）
    #[serde(default)]
    pub builtin: bool,
}

/// 每个插件目录下的 plugin.json 结构
#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PluginMeta {
    /// 插件唯一 ID（必须与所在目录名一致）
    pub id: String,
    pub name: String,
    /// 版本号
    #[serde(default)]
    pub version: String,
    /// 描述
    #[serde(default)]
    pub description: String,
    /// 支持的扩展名列表
    pub extensions: Vec<String>,
    /// URL 模板（{pluginId} 和 {publicPath} 占位符会被替换）
    pub url_template: String,
    /// 项目主页
    #[serde(default)]
    pub homepage: String,
    /// 多个下载源（每个源哈希相同，用户可选择偏好源）
    #[serde(default)]
    pub download_sources: Vec<DownloadSource>,
    /// ZIP 包的 SHA256
    #[serde(default)]
    pub sha256: String,
    /// 打包格式
    #[serde(default)]
    pub archive_format: String,
    /// 包大小（字节）
    #[serde(default)]
    pub size_bytes: u64,
    /// 发布日期（ISO 8601，如 2026-09-27T10:30:00Z，可选，历史数据可能缺失）
    #[serde(default)]
    pub published_at: String,
}

// ========== 插件市场源 ==========

/// 插件市场索引源定义
#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MarketSource {
    /// 唯一标识，如 "official" / "gh-proxy" / 用户自定义 UUID
    pub id: String,
    /// 显示名称，如 "官方仓库" / "GitHub 镜像"
    pub label: String,
    /// 插件索引 JSON 的 URL
    pub url: String,
    /// 是否为内置源（内置源不可删除，但可切换）
    #[serde(default)]
    pub builtin: bool,
}

impl Default for MarketSource {
    fn default() -> Self {
        Self {
            id: String::new(),
            label: String::new(),
            url: String::new(),
            builtin: false,
        }
    }
}

// ========== 用户偏好状态 ==========

/// plugins_state.json 结构（只存用户偏好，不存插件元信息）
#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PluginsState {
    /// 各扩展名用户选择的激活 handler_id
    #[serde(default)]
    pub active_handlers: BTreeMap<String, String>,
    /// 用户偏好的下载源标签
    #[serde(default)]
    pub preferred_download_source_label: Option<String>,
    /// 插件市场源列表（内置 2 个 + 用户自定义）
    #[serde(default = "default_market_sources")]
    pub market_sources: Vec<MarketSource>,
    /// 当前选中的市场源 id
    #[serde(default)]
    pub preferred_market_source_id: Option<String>,
    /// 自定义下载源列表（内置 2 个 + 用户自定义，label 匹配时 url 优先于市场给的）
    #[serde(default = "default_download_sources")]
    pub custom_download_sources: Vec<DownloadSource>,
}

pub fn default_market_sources() -> Vec<MarketSource> {
    vec![
        MarketSource {
            id: "official".to_string(),
            label: "官方仓库 (GitHub)".to_string(),
            url: "https://raw.githubusercontent.com/yunend/openvue-plugins/plugins-data/plugins-index.json".to_string(),
            builtin: true,
        },
        MarketSource {
            id: "gh-proxy".to_string(),
            label: "GitHub 镜像 (gh-proxy)".to_string(),
            url: "https://gh-proxy.com/https://raw.githubusercontent.com/yunend/openvue-plugins/plugins-data/plugins-index.json".to_string(),
            builtin: true,
        },
    ]
}

pub fn default_download_sources() -> Vec<DownloadSource> {
    vec![
        // label 与市场数据中的 downloadSources label 对齐
        DownloadSource {
            label: "GitHub".to_string(),
            url: String::new(), // 空 = 直接用市场给的原始 URL
            priority: 1,
            builtin: true,
        },
        DownloadSource {
            label: "Github Proxy".to_string(),
            url: String::new(), // 空 = 直接用市场给的原始 URL
            priority: 2,
            builtin: true,
        },
        DownloadSource {
            label: "Gitee Release".to_string(),
            url: String::new(), // 用户填 Gitee base URL 后自动重写
            priority: 3,
            builtin: true,
        },
    ]
}

impl Default for PluginsState {
    fn default() -> Self {
        Self {
            active_handlers: BTreeMap::new(),
            preferred_download_source_label: None,
            // 关键：显式调用 serde 配置的 default 函数
            // 让「无 JSON 文件」和「JSON 字段缺失」两个场景都能拿到内置源
            market_sources: default_market_sources(),
            preferred_market_source_id: None,
            custom_download_sources: default_download_sources(),
        }
    }
}

impl PluginsState {
    /// 记录指定扩展名的用户激活选择
    pub fn set_active(&mut self, ext: &str, handler_id: &str) {
        self.active_handlers
            .insert(ext.to_string(), handler_id.to_string());
    }

    /// 清除指定扩展名的激活选择（退化为浏览器默认）
    pub fn clear_active(&mut self, ext: &str) {
        self.active_handlers.remove(ext);
    }
}