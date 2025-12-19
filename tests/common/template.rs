use serde_json::json;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

// ========== AddSmsTemplate Mock Functions ==========

/// Mock 成功添加短信模板
pub async fn mock_add_sms_template_success(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "AddSmsTemplate"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "AddTemplateStatus": {
                    "TemplateId": "123456"
                },
                "RequestId": "req-test-add-template"
            }
        })))
        .mount(mock_server)
        .await;
}

/// Mock 添加模板认证失败
pub async fn mock_add_sms_template_auth_failure(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "AddSmsTemplate"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "Error": {
                    "Code": "AuthFailure.SignatureFailure",
                    "Message": "The provided credentials could not be validated."
                },
                "RequestId": "req-test-add-template-auth-failure"
            }
        })))
        .mount(mock_server)
        .await;
}

// ========== ModifySmsTemplate Mock Functions ==========

/// Mock 成功修改短信模板
pub async fn mock_modify_sms_template_success(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "ModifySmsTemplate"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "AddTemplateStatus": {
                    "TemplateId": "123456"
                },
                "RequestId": "req-test-modify-template"
            }
        })))
        .mount(mock_server)
        .await;
}

/// Mock 修改模板认证失败
pub async fn mock_modify_sms_template_auth_failure(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "ModifySmsTemplate"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "Error": {
                    "Code": "AuthFailure.SignatureFailure",
                    "Message": "The provided credentials could not be validated."
                },
                "RequestId": "req-test-modify-template-auth-failure"
            }
        })))
        .mount(mock_server)
        .await;
}

// ========== DeleteSmsTemplate Mock Functions ==========

/// Mock 成功删除短信模板
pub async fn mock_delete_sms_template_success(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "DeleteSmsTemplate"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "DeleteTemplateStatus": {
                    "DeleteStatus": "Success",
                    "DeleteTime": 1640000000
                },
                "RequestId": "req-test-delete-template"
            }
        })))
        .mount(mock_server)
        .await;
}

/// Mock 删除模板认证失败
pub async fn mock_delete_sms_template_auth_failure(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "DeleteSmsTemplate"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "Error": {
                    "Code": "AuthFailure.SignatureFailure",
                    "Message": "The provided credentials could not be validated."
                },
                "RequestId": "req-test-delete-template-auth-failure"
            }
        })))
        .mount(mock_server)
        .await;
}

// ========== DescribeSmsTemplateList Mock Functions ==========

/// Mock 成功查询短信模板列表
pub async fn mock_describe_sms_template_list_success(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "DescribeSmsTemplateList"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "DescribeTemplateStatusSet": [
                    {
                        "TemplateId": 123456,
                        "International": 0,
                        "StatusCode": 0,
                        "ReviewReply": "审核通过",
                        "TemplateName": "测试模板",
                        "CreateTime": 1640000000
                    }
                ],
                "RequestId": "req-test-describe-template-list"
            }
        })))
        .mount(mock_server)
        .await;
}

/// Mock 查询模板列表认证失败
pub async fn mock_describe_sms_template_list_auth_failure(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "DescribeSmsTemplateList"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "Error": {
                    "Code": "AuthFailure.SignatureFailure",
                    "Message": "The provided credentials could not be validated."
                },
                "RequestId": "req-test-describe-template-list-auth-failure"
            }
        })))
        .mount(mock_server)
        .await;
}
