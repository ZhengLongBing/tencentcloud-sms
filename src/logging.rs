/// 日志宏模块
///
/// 当 `logging` feature 启用时，使用 tracing 记录日志
/// 否则，日志调用为空操作（零成本抽象）

#[cfg(feature = "logging")]
pub use tracing::{debug, error, info, warn};

#[cfg(not(feature = "logging"))]
/// 空日志 debug 宏 - 当 logging feature 未启用时使用
#[macro_export]
macro_rules! log_debug {
    ($($arg:tt)*) => {{}};
}

#[cfg(not(feature = "logging"))]
/// 空日志 info 宏
#[macro_export]
macro_rules! log_info {
    ($($arg:tt)*) => {{}};
}

#[cfg(not(feature = "logging"))]
/// 空日志 warn 宏
#[macro_export]
macro_rules! log_warn {
    ($($arg:tt)*) => {{}};
}

#[cfg(not(feature = "logging"))]
/// 空日志 error 宏
#[macro_export]
macro_rules! log_error {
    ($($arg:tt)*) => {{}};
}

// 当 logging feature 未启用时，导出空宏并重命名为标准名称
#[cfg(not(feature = "logging"))]
pub use log_debug as debug;
#[cfg(not(feature = "logging"))]
pub use log_error as error;
#[cfg(not(feature = "logging"))]
pub use log_info as info;
#[cfg(not(feature = "logging"))]
pub use log_warn as warn;
