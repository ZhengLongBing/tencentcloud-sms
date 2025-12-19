use crate::common;
use tencentcloud_sms::{DeleteSmsSignRequest, SmsError};

/// 冒烟测试 - DeleteSmsSign API
///
/// 测试删除短信签名的基本功能

/// 测试1: 基本成功场景 - 验证删除短信签名功能
#[tokio::test]
async fn test_delete_sms_sign_success() {
    common::init_test_logging();

    let mock_server = common::create_mock_server().await;
    common::sign::mock_delete_sms_sign_success(&mock_server).await;

    let client = common::create_test_client(&mock_server);

    let request = DeleteSmsSignRequest::builder().sign_id(12345).build();

    let result = client.delete_sms_sign(request).await;

    assert!(result.is_ok(), "删除短信签名应该成功");
}

/// 测试2: 认证失败 - 验证错误处理机制
#[tokio::test]
async fn test_delete_sms_sign_auth_failure() {
    common::init_test_logging();

    let mock_server = common::create_mock_server().await;
    common::sign::mock_delete_sms_sign_auth_failure(&mock_server).await;

    let client = common::create_test_client(&mock_server);

    let request = DeleteSmsSignRequest::builder().sign_id(12345).build();

    let result = client.delete_sms_sign(request).await;

    assert!(result.is_err(), "认证失败应该返回错误");
    match result.unwrap_err() {
        SmsError::Authentication { code, .. } => {
            assert_eq!(code, "AuthFailure.SignatureFailure");
        }
        other => panic!("应该返回 Authentication 错误，实际: {:?}", other),
    }
}
