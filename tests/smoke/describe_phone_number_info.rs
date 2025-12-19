use crate::common;
use tencentcloud_sms::{DescribePhoneNumberInfoRequest, SmsError};

/// 冒烟测试 - DescribePhoneNumberInfo API
///
/// 测试查询手机号信息的基本功能

/// 测试1: 基本成功场景 - 验证查询手机号信息功能
#[tokio::test]
async fn test_describe_phone_number_info_success() {
    common::init_test_logging();

    let mock_server = common::create_mock_server().await;
    common::other::mock_describe_phone_number_info_success(&mock_server).await;

    let client = common::create_test_client(&mock_server);

    let request = DescribePhoneNumberInfoRequest::builder()
        .phone_number_set(vec!["+8613800138000"])
        .build();

    let result = client.describe_phone_number_info(request).await;

    assert!(result.is_ok(), "查询手机号信息应该成功");
    let phone_infos = result.unwrap();
    assert_eq!(phone_infos.len(), 1);
    assert_eq!(phone_infos[0].phone_number, "+8613800138000");
    assert_eq!(phone_infos[0].iso_code, "CN");
    assert_eq!(phone_infos[0].nation_code, "86");
}

/// 测试2: 认证失败 - 验证错误处理机制
#[tokio::test]
async fn test_describe_phone_number_info_auth_failure() {
    common::init_test_logging();

    let mock_server = common::create_mock_server().await;
    common::other::mock_describe_phone_number_info_auth_failure(&mock_server).await;

    let client = common::create_test_client(&mock_server);

    let request = DescribePhoneNumberInfoRequest::builder()
        .phone_number_set(vec!["+8613800138000"])
        .build();

    let result = client.describe_phone_number_info(request).await;

    assert!(result.is_err(), "认证失败应该返回错误");
    match result.unwrap_err() {
        SmsError::Authentication { code, .. } => {
            assert_eq!(code, "AuthFailure.SignatureFailure");
        }
        other => panic!("应该返回 Authentication 错误，实际: {:?}", other),
    }
}
