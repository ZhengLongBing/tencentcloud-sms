use crate::common;
use tencentcloud_sms::{SendStatusStatisticsRequest, SmsError};

/// 冒烟测试 - SendStatusStatistics API
///
/// 测试获取发送统计的基本功能

/// 测试1: 基本成功场景 - 验证获取发送统计功能
#[tokio::test]
async fn test_send_status_statistics_success() {
    common::init_test_logging();

    let mock_server = common::create_mock_server().await;
    common::statistics::mock_send_status_statistics_success(&mock_server).await;

    let client = common::create_test_client(&mock_server);

    let request = SendStatusStatisticsRequest::builder()
        .sms_sdk_app_id("1400000000")
        .begin_time("2021122100")
        .end_time("2021122123")
        .limit(10)
        .build();

    let result = client.send_status_statistics(request).await;

    assert!(result.is_ok(), "获取发送统计应该成功");
    let stats = result.unwrap();
    assert_eq!(stats.fee_count, 100);
    assert_eq!(stats.request_count, 120);
    assert_eq!(stats.request_success_count, 110);
}

/// 测试2: 认证失败 - 验证错误处理机制
#[tokio::test]
async fn test_send_status_statistics_auth_failure() {
    common::init_test_logging();

    let mock_server = common::create_mock_server().await;
    common::statistics::mock_send_status_statistics_auth_failure(&mock_server).await;

    let client = common::create_test_client(&mock_server);

    let request = SendStatusStatisticsRequest::builder()
        .sms_sdk_app_id("1400000000")
        .begin_time("2021122100")
        .end_time("2021122123")
        .limit(10)
        .build();

    let result = client.send_status_statistics(request).await;

    assert!(result.is_err(), "认证失败应该返回错误");
    match result.unwrap_err() {
        SmsError::Authentication { code, .. } => {
            assert_eq!(code, "AuthFailure.SignatureFailure");
        }
        other => panic!("应该返回 Authentication 错误，实际: {:?}", other),
    }
}
