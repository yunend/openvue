//! 插件管理命令入口
//! 拆分为 3 个子模块：config / market / install

pub mod plugins_config;
pub mod plugins_market;
pub mod plugins_install;

pub use plugins_config::*;
pub use plugins_market::*;
pub use plugins_install::*;