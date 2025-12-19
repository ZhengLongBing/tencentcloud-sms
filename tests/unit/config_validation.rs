use std::time::Duration;
/// 配置验证测试
use tencentcloud_sms::{ClientConfig, Credential, Endpoint, Region, RetryConfig, SmsClient};

#[test]
fn test_valid_default_config() {
    let config = ClientConfig::default();
    assert!(config.validate().is_ok());
}

#[test]
fn test_zero_timeout_rejected() {
    let config = ClientConfig::builder()
        .timeout(Duration::from_secs(0))
        .build();

    let result = config.validate();
    assert!(result.is_err());
    let err_msg = result.unwrap_err().to_string();
    assert!(err_msg.contains("超时时间不能为 0"));
}

#[test]
fn test_financial_region_requires_region_endpoint() {
    // 金融地域使用 Nearest 接入点应该失败
    let config = ClientConfig::builder()
        .region(Region::ApShanghaiFsi)
        .endpoint(Endpoint::Nearest)
        .build();

    let result = config.validate();
    assert!(result.is_err());
    let err_msg = result.unwrap_err().to_string();
    assert!(err_msg.contains("金融地域"));
    assert!(err_msg.contains("必须使用"));
}

#[test]
fn test_financial_region_with_region_endpoint_accepted() {
    // 金融地域使用 Region 接入点应该成功
    let config = ClientConfig::builder()
        .region(Region::ApShanghaiFsi)
        .endpoint(Endpoint::Region)
        .build();

    assert!(config.validate().is_ok());
}

#[test]
fn test_zero_max_retries_rejected() {
    let retry_config = RetryConfig::builder().max_retries(0).build();

    let config = ClientConfig::builder().retry(Some(retry_config)).build();

    let result = config.validate();
    assert!(result.is_err());
    let err_msg = result.unwrap_err().to_string();
    assert!(err_msg.contains("最大重试次数"));
}

#[test]
fn test_zero_initial_backoff_rejected() {
    let retry_config = RetryConfig::builder()
        .initial_backoff(Duration::from_secs(0))
        .build();

    let config = ClientConfig::builder().retry(Some(retry_config)).build();

    let result = config.validate();
    assert!(result.is_err());
    let err_msg = result.unwrap_err().to_string();
    assert!(err_msg.contains("初始退避时间"));
}

#[test]
fn test_max_backoff_less_than_initial_rejected() {
    let retry_config = RetryConfig::builder()
        .initial_backoff(Duration::from_secs(10))
        .max_backoff(Duration::from_secs(5))
        .build();

    let config = ClientConfig::builder().retry(Some(retry_config)).build();

    let result = config.validate();
    assert!(result.is_err());
    let err_msg = result.unwrap_err().to_string();
    assert!(err_msg.contains("最大退避时间不能小于"));
}

#[test]
fn test_invalid_backoff_multiplier_rejected() {
    let retry_config = RetryConfig::builder().backoff_multiplier(0.5).build();

    let config = ClientConfig::builder().retry(Some(retry_config)).build();

    let result = config.validate();
    assert!(result.is_err());
    let err_msg = result.unwrap_err().to_string();
    assert!(err_msg.contains("退避倍数"));
}

#[test]
fn test_client_creation_with_invalid_config_fails() {
    let invalid_config = ClientConfig::builder()
        .timeout(Duration::from_secs(0))
        .build();

    let result = SmsClient::new(Credential::long_term("test_id", "test_key"), invalid_config);

    assert!(result.is_err());
    match result {
        Err(e) => {
            let err_msg = e.to_string();
            assert!(err_msg.contains("配置错误") || err_msg.contains("超时时间"));
        }
        Ok(_) => panic!("预期客户端创建失败，但成功了"),
    }
}

#[test]
fn test_client_creation_with_valid_config_succeeds() {
    let valid_config = ClientConfig::default();

    let client = SmsClient::new(Credential::long_term("test_id", "test_key"), valid_config);

    assert!(client.is_ok());
}
