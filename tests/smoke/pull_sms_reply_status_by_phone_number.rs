use crate::common;
use tencentcloud_sms::{PullSmsReplyStatusByPhoneNumberRequest, SmsError};

/// 冒烟测试 - PullSmsReplyStatusByPhoneNumber API
///
/// 测试按手机号拉取短信回复状态的基本功能

/// 测试1: 基本成功场景 - 验证按手机号拉取回复功能
#[tokio::test]
async fn test_pull_sms_reply_status_by_phone_success() {
    common::init_test_logging();

    let mock_server = common::create_mock_server().await;
    common::pull_sms_status::mock_pull_sms_reply_status_by_phone_success(&mock_server).await;

    let client = common::create_test_client(&mock_server);

    let request = PullSmsReplyStatusByPhoneNumberRequest::builder()
        .sms_sdk_app_id("1400000000")
        .phone_number("+8613800138000")
        .send_date_time(1640000000)
        .limit(10)
        .build();

    let result = client.pull_sms_reply_status_by_phone_number(request).await;

    assert!(result.is_ok(), "按手机号拉取短信回复状态应该成功");
    let replies = result.unwrap();
    assert_eq!(replies.len(), 1);
    assert_eq!(replies[0].phone_number, "+8613800138000");
    assert_eq!(replies[0].reply_content, "TD");
    assert_eq!(replies[0].sign_name, "测试签名");
}

/// 测试2: 认证失败 - 验证错误处理机制
#[tokio::test]
async fn test_pull_sms_reply_status_by_phone_auth_failure() {
    common::init_test_logging();

    let mock_server = common::create_mock_server().await;
    common::pull_sms_status::mock_pull_sms_reply_status_by_phone_auth_failure(&mock_server).await;

    let client = common::create_test_client(&mock_server);

    let request = PullSmsReplyStatusByPhoneNumberRequest::builder()
        .sms_sdk_app_id("1400000000")
        .phone_number("+8613800138000")
        .send_date_time(1640000000)
        .build();

    let result = client.pull_sms_reply_status_by_phone_number(request).await;

    assert!(result.is_err(), "认证失败应该返回错误");
    match result.unwrap_err() {
        SmsError::Authentication { code, .. } => {
            assert_eq!(code, "AuthFailure.SignatureFailure");
        }
        other => panic!("应该返回 Authentication 错误，实际: {:?}", other),
    }
}
