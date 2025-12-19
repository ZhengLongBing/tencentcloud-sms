use crate::common;
use tencentcloud_sms::{AddSmsTemplateRequest, SmsError};

/// 冒烟测试 - AddSmsTemplate API
///
/// 测试添加短信模板的基本功能

/// 测试1: 基本成功场景 - 验证添加短信模板功能
#[tokio::test]
async fn test_add_sms_template_success() {
    common::init_test_logging();

    let mock_server = common::create_mock_server().await;
    common::template::mock_add_sms_template_success(&mock_server).await;

    let client = common::create_test_client(&mock_server);

    let request = AddSmsTemplateRequest::builder()
        .template_name("测试模板")
        .template_content("您的验证码是{1}，{2}分钟内有效")
        .sms_type(0)
        .international(0)
        .remark("测试用模板")
        .build();

    let result = client.add_sms_template(request).await;

    assert!(result.is_ok(), "添加短信模板应该成功");
    let status = result.unwrap();
    assert_eq!(status.template_id, "123456");
}

/// 测试2: 认证失败 - 验证错误处理机制
#[tokio::test]
async fn test_add_sms_template_auth_failure() {
    common::init_test_logging();

    let mock_server = common::create_mock_server().await;
    common::template::mock_add_sms_template_auth_failure(&mock_server).await;

    let client = common::create_test_client(&mock_server);

    let request = AddSmsTemplateRequest::builder()
        .template_name("测试模板")
        .template_content("您的验证码是{1}，{2}分钟内有效")
        .sms_type(0)
        .international(0)
        .remark("测试用模板")
        .build();

    let result = client.add_sms_template(request).await;

    assert!(result.is_err(), "认证失败应该返回错误");
    match result.unwrap_err() {
        SmsError::Authentication { code, .. } => {
            assert_eq!(code, "AuthFailure.SignatureFailure");
        }
        other => panic!("应该返回 Authentication 错误，实际: {:?}", other),
    }
}
