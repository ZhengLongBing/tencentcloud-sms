use serde_json::json;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

// ========== PullSmsSendStatus Mock Functions ==========

/// Mock 成功拉取短信下发状态
pub async fn mock_pull_sms_send_status_success(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "PullSmsSendStatus"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "PullSmsSendStatusSet": [
                    {
                        "Description": "用户短信送达成功",
                        "CountryCode": "86",
                        "SubscriberNumber": "13800138000",
                        "PhoneNumber": "+8613800138000",
                        "SerialNo": "2024:123456789",
                        "ReportStatus": "SUCCESS",
                        "UserReceiveTime": 1640000000,
                        "SessionContext": ""
                    }
                ],
                "RequestId": "req-test-pull-send-status"
            }
        })))
        .mount(mock_server)
        .await;
}

/// Mock 认证失败
pub async fn mock_pull_sms_send_status_auth_failure(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "PullSmsSendStatus"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "Error": {
                    "Code": "AuthFailure.SignatureFailure",
                    "Message": "The provided credentials could not be validated."
                },
                "RequestId": "req-test-pull-send-auth-failure"
            }
        })))
        .mount(mock_server)
        .await;
}

// ========== PullSmsSendStatusByPhoneNumber Mock Functions ==========

/// Mock 按手机号成功拉取短信下发状态
pub async fn mock_pull_sms_send_status_by_phone_success(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "PullSmsSendStatusByPhoneNumber"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "PullSmsSendStatusSet": [
                    {
                        "Description": "用户短信送达成功",
                        "CountryCode": "86",
                        "SubscriberNumber": "13800138000",
                        "PhoneNumber": "+8613800138000",
                        "SerialNo": "2024:123456789",
                        "ReportStatus": "SUCCESS",
                        "UserReceiveTime": 1640000000,
                        "SessionContext": ""
                    }
                ],
                "RequestId": "req-test-pull-send-by-phone"
            }
        })))
        .mount(mock_server)
        .await;
}

/// Mock 按手机号认证失败
pub async fn mock_pull_sms_send_status_by_phone_auth_failure(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "PullSmsSendStatusByPhoneNumber"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "Error": {
                    "Code": "AuthFailure.SignatureFailure",
                    "Message": "The provided credentials could not be validated."
                },
                "RequestId": "req-test-pull-send-by-phone-auth-failure"
            }
        })))
        .mount(mock_server)
        .await;
}

// ========== PullSmsReplyStatus Mock Functions ==========

/// Mock 成功拉取短信回复状态
pub async fn mock_pull_sms_reply_status_success(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "PullSmsReplyStatus"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "PullSmsReplyStatusSet": [
                    {
                        "CountryCode": "86",
                        "ReplyContent": "TD",
                        "SubscriberNumber": "13800138000",
                        "ExtendCode": "",
                        "ReplyTime": 1640000000,
                        "PhoneNumber": "+8613800138000",
                        "SignName": "测试签名"
                    }
                ],
                "RequestId": "req-test-pull-reply-status"
            }
        })))
        .mount(mock_server)
        .await;
}

/// Mock 拉取回复状态认证失败
pub async fn mock_pull_sms_reply_status_auth_failure(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "PullSmsReplyStatus"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "Error": {
                    "Code": "AuthFailure.SignatureFailure",
                    "Message": "The provided credentials could not be validated."
                },
                "RequestId": "req-test-pull-reply-auth-failure"
            }
        })))
        .mount(mock_server)
        .await;
}

// ========== PullSmsReplyStatusByPhoneNumber Mock Functions ==========

/// Mock 按手机号成功拉取短信回复状态
pub async fn mock_pull_sms_reply_status_by_phone_success(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "PullSmsReplyStatusByPhoneNumber"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "PullSmsReplyStatusSet": [
                    {
                        "CountryCode": "86",
                        "ReplyContent": "TD",
                        "SubscriberNumber": "13800138000",
                        "ExtendCode": "",
                        "ReplyTime": 1640000000,
                        "PhoneNumber": "+8613800138000",
                        "SignName": "测试签名"
                    }
                ],
                "RequestId": "req-test-pull-reply-by-phone"
            }
        })))
        .mount(mock_server)
        .await;
}

/// Mock 按手机号拉取回复状态认证失败
pub async fn mock_pull_sms_reply_status_by_phone_auth_failure(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "PullSmsReplyStatusByPhoneNumber"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "Error": {
                    "Code": "AuthFailure.SignatureFailure",
                    "Message": "The provided credentials could not be validated."
                },
                "RequestId": "req-test-pull-reply-by-phone-auth-failure"
            }
        })))
        .mount(mock_server)
        .await;
}
