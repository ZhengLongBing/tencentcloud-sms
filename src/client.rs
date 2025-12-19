use crate::{
    config::ClientConfig,
    credential::Credential,
    error::{SmsError, SmsResult},
};
use reqwest::Client as HttpClient;
use std::time::Duration;

pub(crate) const API_VERSION: &str = "2021-01-11";

#[derive(Clone)]
pub struct SmsClient {
    pub(crate) credential: Credential,
    pub(crate) config: ClientConfig,
    pub(crate) http_client: HttpClient,
}

impl SmsClient {
    /// 创建新的SMS客户端
    ///
    /// # 参数
    /// - `credential`: API凭证 (SecretId/SecretKey)
    /// - `config`: 客户端配置
    ///
    /// # 错误
    /// - 配置验证失败
    /// - HTTP客户端构建失败(如代理配置错误)
    pub fn new(credential: Credential, config: ClientConfig) -> SmsResult<Self> {
        // 验证配置
        config.validate()?;

        let mut builder = HttpClient::builder()
            .timeout(config.timeout)
            .pool_idle_timeout(Duration::from_secs(90))
            .pool_max_idle_per_host(10);

        if let Some(proxy_url) = &config.proxy {
            let proxy = reqwest::Proxy::all(proxy_url)
                .map_err(|e| SmsError::Configuration(format!("代理配置错误: {}", e)))?;
            builder = builder.proxy(proxy);
        }

        let http_client = builder
            .build()
            .map_err(|e| SmsError::Configuration(format!("HTTP客户端构建失败: {}", e)))?;

        Ok(Self {
            credential,
            config,
            http_client,
        })
    }

    /// 计算退避延迟
    ///
    /// 实现指数退避 + 随机抖动算法
    pub(crate) fn calculate_backoff(&self, attempt: u64, suggested: Option<Duration>) -> Duration {
        // 如果错误提供了重试延迟建议,优先使用
        if let Some(delay) = suggested {
            return delay;
        }

        let retry_config = match &self.config.retry {
            Some(c) => c,
            None => return Duration::from_secs(1),
        };

        // 指数退避: initial * multiplier^(attempt-1)
        let mut delay = retry_config.initial_backoff.as_millis() as f64
            * retry_config.backoff_multiplier.powi(attempt as i32 - 1);

        // 添加随机抖动 (±25%)
        if retry_config.add_jitter {
            use rand::Rng;
            let jitter = rand::rng().random_range(0.75..=1.25);
            delay *= jitter;
        }

        // 限制最大延迟
        Duration::from_millis(delay.min(retry_config.max_backoff.as_millis() as f64) as u64)
    }
}
