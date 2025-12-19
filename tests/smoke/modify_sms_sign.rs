use crate::common;
use tencentcloud_sms::{ModifySmsSignRequest, SmsError};

/// 冒烟测试 - ModifySmsSign API
///
/// 测试修改短信签名的基本功能

/// 测试1: 基本成功场景 - 验证修改短信签名功能
#[tokio::test]
async fn test_modify_sms_sign_success() {
    common::init_test_logging();

    let mock_server = common::create_mock_server().await;
    common::sign::mock_modify_sms_sign_success(&mock_server).await;

    let client = common::create_test_client(&mock_server);

    let request = ModifySmsSignRequest::builder()
        .sign_id(12345)
        .sign_name("修改后的签名")
        .sign_type(0)
        .document_type(0)
        .international(0)
        .sign_purpose(0)
        .proof_image("base64_encoded_image")
        .build();

    let result = client.modify_sms_sign(request).await;

    assert!(result.is_ok(), "修改短信签名应该成功");
    let status = result.unwrap();
    assert_eq!(status.sign_id, 12345);
}

/// 测试2: 认证失败 - 验证错误处理机制
#[tokio::test]
async fn test_modify_sms_sign_auth_failure() {
    common::init_test_logging();

    let mock_server = common::create_mock_server().await;
    common::sign::mock_modify_sms_sign_auth_failure(&mock_server).await;

    let client = common::create_test_client(&mock_server);

    let request = ModifySmsSignRequest::builder()
        .sign_id(12345)
        .sign_name("修改后的签名")
        .sign_type(0)
        .document_type(0)
        .international(0)
        .sign_purpose(0)
        .proof_image("base64_encoded_image")
        .build();

    let result = client.modify_sms_sign(request).await;

    assert!(result.is_err(), "认证失败应该返回错误");
    match result.unwrap_err() {
        SmsError::Authentication { code, .. } => {
            assert_eq!(code, "AuthFailure.SignatureFailure");
        }
        other => panic!("应该返回 Authentication 错误，实际: {:?}", other),
    }
}
