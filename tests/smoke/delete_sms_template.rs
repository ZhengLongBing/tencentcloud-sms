use crate::common;
use tencentcloud_sms::{DeleteSmsTemplateRequest, SmsError};

/// 冒烟测试 - DeleteSmsTemplate API
///
/// 测试删除短信模板的基本功能

/// 测试1: 基本成功场景 - 验证删除短信模板功能
#[tokio::test]
async fn test_delete_sms_template_success() {
    common::init_test_logging();

    let mock_server = common::create_mock_server().await;
    common::template::mock_delete_sms_template_success(&mock_server).await;

    let client = common::create_test_client(&mock_server);

    let request = DeleteSmsTemplateRequest::builder()
        .template_id(123456)
        .build();

    let result = client.delete_sms_template(request).await;

    assert!(result.is_ok(), "删除短信模板应该成功");
}

/// 测试2: 认证失败 - 验证错误处理机制
#[tokio::test]
async fn test_delete_sms_template_auth_failure() {
    common::init_test_logging();

    let mock_server = common::create_mock_server().await;
    common::template::mock_delete_sms_template_auth_failure(&mock_server).await;

    let client = common::create_test_client(&mock_server);

    let request = DeleteSmsTemplateRequest::builder()
        .template_id(123456)
        .build();

    let result = client.delete_sms_template(request).await;

    assert!(result.is_err(), "认证失败应该返回错误");
    match result.unwrap_err() {
        SmsError::Authentication { code, .. } => {
            assert_eq!(code, "AuthFailure.SignatureFailure");
        }
        other => panic!("应该返回 Authentication 错误，实际: {:?}", other),
    }
}
