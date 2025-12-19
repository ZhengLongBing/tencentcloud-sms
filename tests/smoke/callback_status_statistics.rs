use crate::common;
use tencentcloud_sms::{CallbackStatusStatisticsRequest, SmsError};

/// 冒烟测试 - CallbackStatusStatistics API
///
/// 测试获取回执统计的基本功能

/// 测试1: 基本成功场景 - 验证获取回执统计功能
#[tokio::test]
async fn test_callback_status_statistics_success() {
    common::init_test_logging();

    let mock_server = common::create_mock_server().await;
    common::statistics::mock_callback_status_statistics_success(&mock_server).await;

    let client = common::create_test_client(&mock_server);

    let request = CallbackStatusStatisticsRequest::builder()
        .sms_sdk_app_id("1400000000")
        .start_date_time(1640000000)
        .end_data_time(1640086400)
        .limit(10)
        .build();

    let result = client.callback_status_statistics(request).await;

    assert!(result.is_ok(), "获取回执统计应该成功");
    let stats = result.unwrap();
    assert_eq!(stats.callback_count, 100);
    assert_eq!(stats.request_success_count, 95);
}

/// 测试2: 认证失败 - 验证错误处理机制
#[tokio::test]
async fn test_callback_status_statistics_auth_failure() {
    common::init_test_logging();

    let mock_server = common::create_mock_server().await;
    common::statistics::mock_callback_status_statistics_auth_failure(&mock_server).await;

    let client = common::create_test_client(&mock_server);

    let request = CallbackStatusStatisticsRequest::builder()
        .sms_sdk_app_id("1400000000")
        .start_date_time(1640000000)
        .end_data_time(1640086400)
        .limit(10)
        .build();

    let result = client.callback_status_statistics(request).await;

    assert!(result.is_err(), "认证失败应该返回错误");
    match result.unwrap_err() {
        SmsError::Authentication { code, .. } => {
            assert_eq!(code, "AuthFailure.SignatureFailure");
        }
        other => panic!("应该返回 Authentication 错误，实际: {:?}", other),
    }
}
