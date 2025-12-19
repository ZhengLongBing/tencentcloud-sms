use tencentcloud_sms::{ClientConfig, Credential, Endpoint, SmsClient};
use wiremock::MockServer;

/// 创建测试用的 Mock 服务器
pub async fn create_mock_server() -> MockServer {
    MockServer::start().await
}

/// 创建测试用的 SMS 客户端，连接到 mock server
pub fn create_test_client(mock_server: &MockServer) -> SmsClient {
    // wiremock 使用 HTTP，所以我们需要特殊处理
    // 正常的endpoint host不包含协议，所以我们直接使用 host:port
    let address = mock_server.address();
    let host = address.to_string();

    let config = ClientConfig::builder()
        .is_https(false)
        .endpoint(Endpoint::Custom(host.to_string()))
        .timeout(std::time::Duration::from_secs(5)) // 测试超时设置短一点
        .build();

    // 创建客户端时需要自定义 HTTP 客户端，因为 mock server 使用 HTTP 而不是 HTTPS
    // 我们需要修改这个策略
    SmsClient::new(
        Credential::long_term("test_secret_id", "test_secret_key"),
        config,
    )
    .expect("创建测试客户端失败")
}
