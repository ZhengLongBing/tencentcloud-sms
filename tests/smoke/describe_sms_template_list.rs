use crate::common;
use tencentcloud_sms::{DescribeSmsTemplateListRequest, SmsError};

/// 冒烟测试 - DescribeSmsTemplateList API
///
/// 测试查询短信模板列表的基本功能

/// 测试1: 基本成功场景 - 验证查询短信模板列表功能
#[tokio::test]
async fn test_describe_sms_template_list_success() {
    common::init_test_logging();

    let mock_server = common::create_mock_server().await;
    common::template::mock_describe_sms_template_list_success(&mock_server).await;

    let client = common::create_test_client(&mock_server);

    let request = DescribeSmsTemplateListRequest::builder()
        .template_id_set(vec![123456])
        .international(0)
        .build();

    let result = client.describe_sms_template_list(request).await;

    assert!(result.is_ok(), "查询短信模板列表应该成功");
    let templates = result.unwrap();
    assert_eq!(templates.len(), 1);
    assert_eq!(templates[0].template_id, 123456);
    assert_eq!(templates[0].template_name, "测试模板");
    assert_eq!(templates[0].status_code, 0);
}

/// 测试2: 认证失败 - 验证错误处理机制
#[tokio::test]
async fn test_describe_sms_template_list_auth_failure() {
    common::init_test_logging();

    let mock_server = common::create_mock_server().await;
    common::template::mock_describe_sms_template_list_auth_failure(&mock_server).await;

    let client = common::create_test_client(&mock_server);

    let request = DescribeSmsTemplateListRequest::builder()
        .template_id_set(vec![123456])
        .international(0)
        .build();

    let result = client.describe_sms_template_list(request).await;

    assert!(result.is_err(), "认证失败应该返回错误");
    match result.unwrap_err() {
        SmsError::Authentication { code, .. } => {
            assert_eq!(code, "AuthFailure.SignatureFailure");
        }
        other => panic!("应该返回 Authentication 错误，实际: {:?}", other),
    }
}
