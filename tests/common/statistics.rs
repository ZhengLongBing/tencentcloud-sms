use serde_json::json;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

// ========== SendStatusStatistics Mock Functions ==========

/// Mock 成功获取发送统计
pub async fn mock_send_status_statistics_success(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "SendStatusStatistics"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "SendStatusStatistics": {
                    "FeeCount": 100,
                    "RequestCount": 120,
                    "RequestSuccessCount": 110
                },
                "RequestId": "req-test-send-statistics"
            }
        })))
        .mount(mock_server)
        .await;
}

/// Mock 获取发送统计认证失败
pub async fn mock_send_status_statistics_auth_failure(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "SendStatusStatistics"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "Error": {
                    "Code": "AuthFailure.SignatureFailure",
                    "Message": "The provided credentials could not be validated."
                },
                "RequestId": "req-test-send-statistics-auth-failure"
            }
        })))
        .mount(mock_server)
        .await;
}

// ========== CallbackStatusStatistics Mock Functions ==========

/// Mock 成功获取回执统计
pub async fn mock_callback_status_statistics_success(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "CallbackStatusStatistics"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "CallbackStatusStatistics": {
                    "CallbackCount": 100,
                    "RequestSuccessCount": 95,
                    "CallbackFailCount": 5,
                    "CallbackSuccessCount": 90,
                    "InternalErrorCount": 0,
                    "InvalidNumberCount": 0,
                    "ShutdownErrorCount": 0,
                    "BlackListCount": 0,
                    "FrequencyLimitCount": 0
                },
                "RequestId": "req-test-callback-statistics"
            }
        })))
        .mount(mock_server)
        .await;
}

/// Mock 获取回执统计认证失败
pub async fn mock_callback_status_statistics_auth_failure(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "CallbackStatusStatistics"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "Error": {
                    "Code": "AuthFailure.SignatureFailure",
                    "Message": "The provided credentials could not be validated."
                },
                "RequestId": "req-test-callback-statistics-auth-failure"
            }
        })))
        .mount(mock_server)
        .await;
}

// ========== SmsPackagesStatistics Mock Functions ==========

/// Mock 成功获取套餐包统计
pub async fn mock_sms_packages_statistics_success(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "SmsPackagesStatistics"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "SmsPackagesStatisticsSet": [
                    {
                        "PackageCreateTime": 1640000000,
                        "PackageEffectiveTime": 1640000000,
                        "PackageExpiredTime": 1670000000,
                        "AmountOfPackage": 10000,
                        "TypeOfPackage": 0,
                        "PackageId": 12345,
                        "CurrentUsage": 5000
                    }
                ],
                "RequestId": "req-test-packages-statistics"
            }
        })))
        .mount(mock_server)
        .await;
}

/// Mock 获取套餐包统计认证失败
pub async fn mock_sms_packages_statistics_auth_failure(mock_server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/"))
        .and(header("X-TC-Action", "SmsPackagesStatistics"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "Response": {
                "Error": {
                    "Code": "AuthFailure.SignatureFailure",
                    "Message": "The provided credentials could not be validated."
                },
                "RequestId": "req-test-packages-statistics-auth-failure"
            }
        })))
        .mount(mock_server)
        .await;
}
