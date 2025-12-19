use serde_json::json;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

/// Mock 成功的 SendSms 响应
pub async fn mock_send_sms_success(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "SendSms"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "SendStatusSet": [{
                    "SerialNo": "2024:123456789",
                    "PhoneNumber": "+8613800138000",
                    "Fee": 1,
                    "SessionContext": "",
                    "Code": "Ok",
                    "Message": "send success",
                    "IsoCode": "CN"
                }],
                "RequestId": "req-test-123456"
            }
        })))
        .mount(mock_server)
        .await;
}

/// Mock SendSms 多个号码全部成功
pub async fn mock_send_sms_multiple_success(mock_server: &MockServer, phones: Vec<&str>) {
    let send_status: Vec<_> = phones
        .iter()
        .enumerate()
        .map(|(idx, phone)| {
            json!({
                "SerialNo": format!("2024:{}", 123456789 + idx),
                "PhoneNumber": phone,
                "Fee": 1,
                "SessionContext": "",
                "Code": "Ok",
                "Message": "send success",
                "IsoCode": "CN"
            })
        })
        .collect();

    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "SendSms"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "SendStatusSet": send_status,
                "RequestId": "req-test-multiple-success"
            }
        })))
        .mount(mock_server)
        .await;
}

/// Mock SendSms 部分失败
pub async fn mock_send_sms_partial_failure(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "SendSms"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "SendStatusSet": [
                    {
                        "SerialNo": "2024:123456789",
                        "PhoneNumber": "+8613800138000",
                        "Fee": 1,
                        "SessionContext": "",
                        "Code": "Ok",
                        "Message": "send success",
                        "IsoCode": "CN"
                    },
                    {
                        "SerialNo": "2024:123456790",
                        "PhoneNumber": "+8613800138001",
                        "Fee": 0,
                        "SessionContext": "",
                        "Code": "FailedOperation.PhoneNumberInBlacklist",
                        "Message": "mobile number in blacklist",
                        "IsoCode": "CN"
                    }
                ],
                "RequestId": "req-test-partial-failure"
            }
        })))
        .mount(mock_server)
        .await;
}

/// Mock SendSms 认证失败
pub async fn mock_send_sms_auth_failure(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "SendSms"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "Error": {
                    "Code": "AuthFailure.SignatureFailure",
                    "Message": "The provided credentials could not be validated. Please check your signature is correct."
                },
                "RequestId": "req-test-auth-failure"
            }
        })))
        .mount(mock_server)
        .await;
}

/// Mock SendSms 参数错误
pub async fn mock_send_sms_invalid_parameter(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "SendSms"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "Error": {
                    "Code": "InvalidParameter.PhoneNumberInvalid",
                    "Message": "Invalid phone number format"
                },
                "RequestId": "req-test-invalid-param"
            }
        })))
        .mount(mock_server)
        .await;
}
