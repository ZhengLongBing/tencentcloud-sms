use crate::common;
use tencentcloud_sms::{DescribeSmsSignListRequest, SmsError};

/// 冒烟测试 - DescribeSmsSignList API
///
/// 测试查询短信签名列表的基本功能

/// 测试1: 基本成功场景 - 验证查询短信签名列表功能
#[tokio::test]
async fn test_describe_sms_sign_list_success() {
    common::init_test_logging();

    let mock_server = common::create_mock_server().await;
    common::sign::mock_describe_sms_sign_list_success(&mock_server).await;

    let client = common::create_test_client(&mock_server);

    let request = DescribeSmsSignListRequest::builder()
        .sign_id_set(vec![12345])
        .international(0)
        .build();

    let result = client.describe_sms_sign_list(request).await;

    assert!(result.is_ok(), "查询短信签名列表应该成功");
    let signs = result.unwrap();
    assert_eq!(signs.len(), 1);
    assert_eq!(signs[0].sign_id, 12345);
    assert_eq!(signs[0].sign_name, "测试签名");
    assert_eq!(signs[0].status_code, 0);
}

/// 测试2: 认证失败 - 验证错误处理机制
#[tokio::test]
async fn test_describe_sms_sign_list_auth_failure() {
    common::init_test_logging();

    let mock_server = common::create_mock_server().await;
    common::sign::mock_describe_sms_sign_list_auth_failure(&mock_server).await;

    let client = common::create_test_client(&mock_server);

    let request = DescribeSmsSignListRequest::builder()
        .sign_id_set(vec![12345])
        .international(0)
        .build();

    let result = client.describe_sms_sign_list(request).await;

    assert!(result.is_err(), "认证失败应该返回错误");
    match result.unwrap_err() {
        SmsError::Authentication { code, .. } => {
            assert_eq!(code, "AuthFailure.SignatureFailure");
        }
        other => panic!("应该返回 Authentication 错误，实际: {:?}", other),
    }
}
