use crate::common;
use tencentcloud_sms::{ReportConversionRequest, SmsError};

/// 冒烟测试 - ReportConversion API
///
/// 测试上报转化的基本功能

/// 测试1: 基本成功场景 - 验证上报转化功能
#[tokio::test]
async fn test_report_conversion_success() {
    common::init_test_logging();

    let mock_server = common::create_mock_server().await;
    common::other::mock_report_conversion_success(&mock_server).await;

    let client = common::create_test_client(&mock_server);

    let request = ReportConversionRequest::builder()
        .sms_sdk_app_id("1400000000")
        .serial_no("2024:123456789")
        .conversion_time(1640000000)
        .build();

    let result = client.report_conversion(request).await;

    assert!(result.is_ok(), "上报转化应该成功");
    let status = result.unwrap();
    assert_eq!(status.code, "Ok");
}

/// 测试2: 认证失败 - 验证错误处理机制
#[tokio::test]
async fn test_report_conversion_auth_failure() {
    common::init_test_logging();

    let mock_server = common::create_mock_server().await;
    common::other::mock_report_conversion_auth_failure(&mock_server).await;

    let client = common::create_test_client(&mock_server);

    let request = ReportConversionRequest::builder()
        .sms_sdk_app_id("1400000000")
        .serial_no("2024:123456789")
        .conversion_time(1640000000)
        .build();

    let result = client.report_conversion(request).await;

    assert!(result.is_err(), "认证失败应该返回错误");
    match result.unwrap_err() {
        SmsError::Authentication { code, .. } => {
            assert_eq!(code, "AuthFailure.SignatureFailure");
        }
        other => panic!("应该返回 Authentication 错误，实际: {:?}", other),
    }
}
