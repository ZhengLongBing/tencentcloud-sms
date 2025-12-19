use serde_json::json;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

// ========== DescribePhoneNumberInfo Mock Functions ==========

/// Mock 成功查询手机号信息
pub async fn mock_describe_phone_number_info_success(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "DescribePhoneNumberInfo"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "PhoneNumberInfoSet": [
                    {
                        "Code": "Ok",
                        "Message": "Success",
                        "PhoneNumber": "+8613800138000",
                        "IsoCode": "CN",
                        "IsoName": "China",
                        "NationCode": "86",
                        "SubscriberNumber": "13800138000"
                    }
                ],
                "RequestId": "req-test-describe-phone-info"
            }
        })))
        .mount(mock_server)
        .await;
}

/// Mock 查询手机号信息认证失败
pub async fn mock_describe_phone_number_info_auth_failure(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "DescribePhoneNumberInfo"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "Error": {
                    "Code": "AuthFailure.SignatureFailure",
                    "Message": "The provided credentials could not be validated."
                },
                "RequestId": "req-test-describe-phone-info-auth-failure"
            }
        })))
        .mount(mock_server)
        .await;
}

// ========== ReportConversion Mock Functions ==========

/// Mock 成功上报转化
pub async fn mock_report_conversion_success(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "ReportConversion"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "ReportConversionStatus": {
                    "Code": "Ok",
                    "Message": "Success"
                },
                "RequestId": "req-test-report-conversion"
            }
        })))
        .mount(mock_server)
        .await;
}

/// Mock 上报转化认证失败
pub async fn mock_report_conversion_auth_failure(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "ReportConversion"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "Error": {
                    "Code": "AuthFailure.SignatureFailure",
                    "Message": "The provided credentials could not be validated."
                },
                "RequestId": "req-test-report-conversion-auth-failure"
            }
        })))
        .mount(mock_server)
        .await;
}
