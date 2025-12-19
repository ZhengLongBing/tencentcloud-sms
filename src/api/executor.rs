use crate::api::common::{ApiRequest, TIMEOUT_MULTIPLIER};
use crate::logging::{debug, error, info, warn};
use crate::signature::Signer;
use crate::{SmsClient, SmsError, SmsResult};
use secrecy::ExposeSecret;

impl SmsClient {
    /// 通用的 API 执行方法，支持重试和超时
    ///
    /// 此方法封装了所有 API 请求的公共逻辑：
    /// - 参数验证
    /// - 重试机制（指数退避）
    /// - 超时控制
    /// - HTTP 请求构建
    /// - 签名生成
    /// - 响应解析
    pub async fn execute<Req>(&self, request: Req) -> SmsResult<Req::Output>
    where
        Req: ApiRequest,
    {
        // 验证请求参数
        request
            .validate()
            .map_err(|e| SmsError::Configuration(e.to_string()))?;

        debug!("开始执行 API: {}", Req::ACTION);

        // 设置总超时时间为配置超时时间的倍数
        let total_timeout = self.config.timeout * TIMEOUT_MULTIPLIER;
        debug!("设置总超时时间: {:?}", total_timeout);

        // 使用 timeout 包装整个重试逻辑
        let result = tokio::time::timeout(total_timeout, async {
            let mut attempt = 0;
            let max_attempts = self
                .config
                .retry
                .as_ref()
                .map(|r| r.max_retries + 1)
                .unwrap_or(1);

            loop {
                attempt += 1;
                debug!("尝试执行 API，第 {}/{} 次", attempt, max_attempts);

                match self.execute_once(&request).await {
                    Ok(result) => {
                        info!("API 执行成功: {}", Req::ACTION);
                        return Ok(result);
                    }
                    Err(e) if e.is_retryable() && attempt < max_attempts => {
                        let delay = self.calculate_backoff(attempt, e.retry_after());
                        warn!("API 执行失败，将在 {:?} 后重试: {}", delay, e);
                        tokio::time::sleep(delay).await;
                    }
                    Err(e) => {
                        error!("API 执行失败: {}", e);
                        return Err(e);
                    }
                }
            }
        })
        .await;

        match result {
            Ok(r) => r,
            Err(_) => {
                error!("API 执行总超时: {:?}", total_timeout);
                Err(SmsError::Configuration(format!(
                    "请求总超时: {:?}",
                    total_timeout
                )))
            }
        }
    }

    /// 单次执行 API 请求（不重试）
    async fn execute_once<Req>(&self, request: &Req) -> SmsResult<Req::Output>
    where
        Req: ApiRequest,
    {
        let timestamp = chrono::Utc::now().timestamp();
        let payload = serde_json::to_string(request)?;
        let host = self.config.host();

        let url = if self.config.is_https {
            format!("https://{}/", host)
        } else {
            format!("http://{}/", host)
        };

        debug!("准备发送 HTTP 请求到: {}", url);

        // 生成签名
        let signer = Signer::new(
            self.credential.secret_id(),
            self.credential.secret_key().expose_secret(),
            host,
            Req::ACTION,
            &payload,
            timestamp,
        );
        let authorization = signer.authorization();

        debug!("签名生成完成，时间戳: {}", timestamp);

        // 构造请求
        let mut req_builder = self
            .http_client
            .post(&url)
            .header("Authorization", authorization)
            .header("Content-Type", "application/json; charset=utf-8")
            .header("Host", host)
            .header("X-TC-Action", Req::ACTION)
            .header("X-TC-Version", crate::client::API_VERSION)
            .header("X-TC-Timestamp", timestamp.to_string())
            .header("X-TC-Region", self.config.region.as_str());

        // 添加 Token（临时凭证）
        if let Some(token) = self.credential.token() {
            req_builder = req_builder.header("X-TC-Token", token.expose_secret() as &str);
        }

        // 发送请求
        debug!("发送 HTTP POST 请求");
        let response = req_builder.body(payload).send().await?;

        let status = response.status();
        debug!("收到 HTTP 响应，状态码: {}", status);

        // 检查 HTTP 状态码
        let response = response.error_for_status().map_err(|e| {
            error!("HTTP 请求失败，状态码: {}: {}", status, e);
            SmsError::Http(e)
        })?;

        let response_text = response.text().await?;

        // 解析响应
        debug!("解析响应 JSON");
        let parsed_response = Req::parse_response(&response_text)?;

        // 处理响应
        Req::handle_response(parsed_response)
    }
}
