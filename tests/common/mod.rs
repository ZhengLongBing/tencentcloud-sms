/// 测试通用工具模块
///
/// 这个模块包含测试所需的各种辅助函数和工具，按功能划分为不同的子模块：
/// - client: 客户端创建和配置相关
/// - send_sms: SendSms API 的 mock 响应
/// - pull_sms_status: PullSmsStatus 相关 API 的 mock 响应
/// - template: Template 相关 API 的 mock 响应
/// - statistics: Statistics 相关 API 的 mock 响应
/// - sign: Sign 相关 API 的 mock 响应
/// - other: Other 相关 API 的 mock 响应
// 子模块声明
pub mod client;
pub mod other;
pub mod pull_sms_status;
pub mod send_sms;
pub mod sign;
pub mod statistics;
pub mod template;

// 重新导出常用的公共API，方便测试代码直接使用 common::xxx
pub use client::{create_mock_server, create_test_client};
pub use send_sms::{
    mock_send_sms_auth_failure, mock_send_sms_invalid_parameter, mock_send_sms_multiple_success,
    mock_send_sms_partial_failure, mock_send_sms_success,
};

/// 初始化测试日志
///
/// 为测试设置日志输出，方便调试。
/// 可以在每个测试函数开始时调用。
pub fn init_test_logging() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter("debug")
        .with_test_writer()
        .try_init();
}
