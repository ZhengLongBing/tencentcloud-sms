use crate::common;
use tencentcloud_sms::{SmsError, SmsPackagesStatisticsRequest};

/// 冒烟测试 - SmsPackagesStatistics API
///
/// 测试获取套餐包统计的基本功能

/// 测试1: 基本成功场景 - 验证获取套餐包统计功能
#[tokio::test]
async fn test_sms_packages_statistics_success() {
    common::init_test_logging();

    let mock_server = common::create_mock_server().await;
    common::statistics::mock_sms_packages_statistics_success(&mock_server).await;

    let client = common::create_test_client(&mock_server);

    let request = SmsPackagesStatisticsRequest::builder()
        .sms_sdk_app_id("1400000000")
        .limit(10)
        .build();

    let result = client.sms_packages_statistics(request).await;

    assert!(result.is_ok(), "获取套餐包统计应该成功");
    let packages = result.unwrap();
    assert_eq!(packages.len(), 1);
    assert_eq!(packages[0].package_id, 12345);
    assert_eq!(packages[0].amount_of_package, 10000);
    assert_eq!(packages[0].current_usage, 5000);
}

/// 测试2: 认证失败 - 验证错误处理机制
#[tokio::test]
async fn test_sms_packages_statistics_auth_failure() {
    common::init_test_logging();

    let mock_server = common::create_mock_server().await;
    common::statistics::mock_sms_packages_statistics_auth_failure(&mock_server).await;

    let client = common::create_test_client(&mock_server);

    let request = SmsPackagesStatisticsRequest::builder()
        .sms_sdk_app_id("1400000000")
        .limit(10)
        .build();

    let result = client.sms_packages_statistics(request).await;

    assert!(result.is_err(), "认证失败应该返回错误");
    match result.unwrap_err() {
        SmsError::Authentication { code, .. } => {
            assert_eq!(code, "AuthFailure.SignatureFailure");
        }
        other => panic!("应该返回 Authentication 错误，实际: {:?}", other),
    }
}
