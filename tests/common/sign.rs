use serde_json::json;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

// ========== AddSmsSign Mock Functions ==========

/// Mock 成功添加短信签名
pub async fn mock_add_sms_sign_success(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "AddSmsSign"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "AddSignStatus": {
                    "SignId": 12345
                },
                "RequestId": "req-test-add-sign"
            }
        })))
        .mount(mock_server)
        .await;
}

/// Mock 添加签名认证失败
pub async fn mock_add_sms_sign_auth_failure(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "AddSmsSign"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "Error": {
                    "Code": "AuthFailure.SignatureFailure",
                    "Message": "The provided credentials could not be validated."
                },
                "RequestId": "req-test-add-sign-auth-failure"
            }
        })))
        .mount(mock_server)
        .await;
}

// ========== ModifySmsSign Mock Functions ==========

/// Mock 成功修改短信签名
pub async fn mock_modify_sms_sign_success(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "ModifySmsSign"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "AddSignStatus": {
                    "SignId": 12345
                },
                "RequestId": "req-test-modify-sign"
            }
        })))
        .mount(mock_server)
        .await;
}

/// Mock 修改签名认证失败
pub async fn mock_modify_sms_sign_auth_failure(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "ModifySmsSign"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "Error": {
                    "Code": "AuthFailure.SignatureFailure",
                    "Message": "The provided credentials could not be validated."
                },
                "RequestId": "req-test-modify-sign-auth-failure"
            }
        })))
        .mount(mock_server)
        .await;
}

// ========== DeleteSmsSign Mock Functions ==========

/// Mock 成功删除短信签名
pub async fn mock_delete_sms_sign_success(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "DeleteSmsSign"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "DeleteSignStatus": {
                    "DeleteStatus": "Success",
                    "DeleteTime": 1640000000
                },
                "RequestId": "req-test-delete-sign"
            }
        })))
        .mount(mock_server)
        .await;
}

/// Mock 删除签名认证失败
pub async fn mock_delete_sms_sign_auth_failure(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "DeleteSmsSign"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "Error": {
                    "Code": "AuthFailure.SignatureFailure",
                    "Message": "The provided credentials could not be validated."
                },
                "RequestId": "req-test-delete-sign-auth-failure"
            }
        })))
        .mount(mock_server)
        .await;
}

// ========== DescribeSmsSignList Mock Functions ==========

/// Mock 成功查询短信签名列表
pub async fn mock_describe_sms_sign_list_success(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "DescribeSmsSignList"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "DescribeSignListStatusSet": [
                    {
                        "SignId": 12345,
                        "International": 0,
                        "StatusCode": 0,
                        "ReviewReply": "审核通过",
                        "SignName": "测试签名",
                        "CreateTime": 1640000000
                    }
                ],
                "RequestId": "req-test-describe-sign-list"
            }
        })))
        .mount(mock_server)
        .await;
}

/// Mock 查询签名列表认证失败
pub async fn mock_describe_sms_sign_list_auth_failure(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "DescribeSmsSignList"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "Error": {
                    "Code": "AuthFailure.SignatureFailure",
                    "Message": "The provided credentials could not be validated."
                },
                "RequestId": "req-test-describe-sign-list-auth-failure"
            }
        })))
        .mount(mock_server)
        .await;
}
