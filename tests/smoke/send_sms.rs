use crate::common;
use tencentcloud_sms::{SendSmsRequest, SmsError, SmsStatusCode};

/// 冒烟测试（Smoke Tests）
///
/// 冒烟测试用于验证系统的基本功能是否正常工作。
/// 这些测试应该快速执行，覆盖主要的代码路径。
///
/// 核心测试范围：
/// 1. 基本成功场景 - 验证核心功能可用
/// 2. 认证失败 - 验证错误处理机制
/// 3. 部分失败 - 验证多号码场景的错误处理

/// 测试1: 基本成功场景 - 验证核心发送功能
#[tokio::test]
async fn test_send_sms_basic_success() {
    common::init_test_logging();

    let mock_server = common::create_mock_server().await;
    common::mock_send_sms_success(&mock_server).await;

    let client = common::create_test_client(&mock_server);

    let request = SendSmsRequest::builder()
        .phone_number_set(vec!["+8613800138000"])
        .sms_sdk_app_id("1400000000")
        .template_id("123456")
        .sign_name("测试签名")
        .template_param_set(vec!["666666", "5"])
        .build();

    let result = client.send_sms(request).await;

    assert!(result.is_ok(), "发送短信应该成功");
    let statuses = result.unwrap();
    assert_eq!(statuses.len(), 1);
    assert_eq!(statuses[0].phone_number, "+8613800138000");
    assert_eq!(statuses[0].code, SmsStatusCode::Ok);
    assert!(statuses[0].is_success());
}

/// 测试2: 认证失败 - 验证错误处理机制
#[tokio::test]
async fn test_send_sms_auth_failure() {
    common::init_test_logging();

    let mock_server = common::create_mock_server().await;
    common::mock_send_sms_auth_failure(&mock_server).await;

    let client = common::create_test_client(&mock_server);

    let request = SendSmsRequest::builder()
        .phone_number_set(vec!["+8613800138000"])
        .sms_sdk_app_id("1400000000")
        .template_id("123456")
        .build();

    let result = client.send_sms(request).await;

    assert!(result.is_err(), "认证失败应该返回错误");
    match result.unwrap_err() {
        SmsError::Authentication { code, .. } => {
            assert_eq!(code, "AuthFailure.SignatureFailure");
        }
        other => panic!("应该返回 Authentication 错误，实际: {:?}", other),
    }
}

/// 测试3: 部分失败 - 验证多号码场景的错误处理
#[tokio::test]
async fn test_send_sms_partial_failure() {
    common::init_test_logging();

    let mock_server = common::create_mock_server().await;
    common::mock_send_sms_partial_failure(&mock_server).await;

    let client = common::create_test_client(&mock_server);

    let request = SendSmsRequest::builder()
        .phone_number_set(vec!["+8613800138000", "+8613800138001"])
        .sms_sdk_app_id("1400000000")
        .template_id("123456")
        .build();

    let result = client.send_sms(request).await;

    assert!(result.is_err(), "部分失败应该返回错误");
    match result.unwrap_err() {
        SmsError::PartialFailure { succeeded, failed } => {
            assert_eq!(succeeded.len(), 1, "应该有1个成功");
            assert_eq!(failed.len(), 1, "应该有1个失败");
            assert_eq!(succeeded[0].phone_number, "+8613800138000");
            assert_eq!(failed[0].phone_number, "+8613800138001");
        }
        other => panic!("应该返回 PartialFailure 错误，实际: {:?}", other),
    }
}

/// 测试4: 参数错误 - 验证参数验证机制
#[tokio::test]
async fn test_send_sms_invalid_parameter() {
    common::init_test_logging();

    let mock_server = common::create_mock_server().await;
    common::mock_send_sms_invalid_parameter(&mock_server).await;

    let client = common::create_test_client(&mock_server);

    let request = SendSmsRequest::builder()
        .phone_number_set(vec!["invalid_phone"])
        .sms_sdk_app_id("1400000000")
        .template_id("123456")
        .build();

    let result = client.send_sms(request).await;

    assert!(result.is_err(), "参数错误应该返回错误");
    match result.unwrap_err() {
        SmsError::InvalidParameter { code, .. } => {
            assert_eq!(code, "InvalidParameter.PhoneNumberInvalid");
        }
        other => panic!("应该返回 InvalidParameter 错误，实际: {:?}", other),
    }
}

/// 测试5: 多号码成功 - 验证批量发送功能
#[tokio::test]
async fn test_send_sms_multiple_phones() {
    common::init_test_logging();

    let mock_server = common::create_mock_server().await;
    let phones = vec!["+8613800138000", "+8613800138001", "+8613800138002"];
    common::mock_send_sms_multiple_success(&mock_server, phones.clone()).await;

    let client = common::create_test_client(&mock_server);

    let request = SendSmsRequest::builder()
        .phone_number_set(phones.clone())
        .sms_sdk_app_id("1400000000")
        .template_id("123456")
        .sign_name("测试签名")
        .build();

    let result = client.send_sms(request).await;

    assert!(result.is_ok(), "批量发送短信应该成功");
    let statuses = result.unwrap();
    assert_eq!(statuses.len(), 3);

    for (idx, status) in statuses.iter().enumerate() {
        assert_eq!(status.phone_number, phones[idx]);
        assert!(status.is_success());
    }
}
