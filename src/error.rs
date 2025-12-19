use crate::api::send_sms::response::SendStatus;
use std::time::Duration;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SmsError {
    #[error("HTTP请求失败: {0}")]
    Http(#[from] reqwest::Error),

    #[error("JSON序列化失败: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("认证失败 [{code}]: {message} (request_id: {request_id})")]
    Authentication {
        code: String,
        message: String,
        request_id: String,
    },

    #[error("参数错误 [{code}]: {message} (request_id: {request_id})")]
    InvalidParameter {
        code: String,
        message: String,
        request_id: String,
    },

    #[error(
        "频率限制 [{code}]: {message}, 建议重试延迟: {retry_after:?} (request_id: {request_id})"
    )]
    RateLimited {
        code: String,
        message: String,
        retry_after: Option<Duration>,
        request_id: String,
    },

    #[error("余额不足: {message} (request_id: {request_id})")]
    InsufficientBalance {
        code: String,
        message: String,
        request_id: String,
    },

    #[error("业务错误 [{code}]: {message} (request_id: {request_id})")]
    Business {
        code: String,
        message: String,
        request_id: String,
    },

    #[error("内部错误 [{code}]: {message} (request_id: {request_id})")]
    Internal {
        code: String,
        message: String,
        request_id: String,
    },

    #[error("部分号码发送失败: 成功 {} 个, 失败 {} 个", succeeded.len(), failed.len())]
    PartialFailure {
        succeeded: Vec<SendStatus>,
        failed: Vec<SendStatus>,
    },

    #[error("配置错误: {0}")]
    Configuration(String),

    #[error("API 响应异常: {0}")]
    UnexpectedResponse(String),
}

impl SmsError {
    /// 判断错误是否可重试
    pub fn is_retryable(&self) -> bool {
        matches!(
            self,
            Self::Http(_) | Self::RateLimited { .. } | Self::Internal { .. }
        )
    }

    /// 获取建议的重试延迟时间
    pub fn retry_after(&self) -> Option<Duration> {
        match self {
            Self::RateLimited { retry_after, .. } => *retry_after,
            Self::Internal { .. } => Some(Duration::from_millis(100)),
            _ => None,
        }
    }

    /// 获取请求ID(如果存在)
    pub fn request_id(&self) -> Option<&str> {
        match self {
            Self::Authentication { request_id, .. }
            | Self::InvalidParameter { request_id, .. }
            | Self::RateLimited { request_id, .. }
            | Self::InsufficientBalance { request_id, .. }
            | Self::Business { request_id, .. }
            | Self::Internal { request_id, .. } => Some(request_id),
            _ => None,
        }
    }

    /// 判断是否为部分失败错误
    ///
    /// # 示例
    /// ```ignore
    /// match client.send_sms(request).await {
    ///     Ok(results) => { /* 全部成功 */ }
    ///     Err(e) if e.is_partial_failure() => {
    ///         // 部分失败,可以获取成功和失败的数据
    ///         let (succeeded, failed) = e.partial_results().unwrap();
    ///         println!("成功: {}, 失败: {}", succeeded.len(), failed.len());
    ///     }
    ///     Err(e) => { /* 其他错误 */ }
    /// }
    /// ```
    pub fn is_partial_failure(&self) -> bool {
        matches!(self, Self::PartialFailure { .. })
    }

    /// 获取部分失败的详细数据
    ///
    /// 返回 `(成功列表, 失败列表)` 的引用,仅当错误为 `PartialFailure` 时返回 `Some`
    ///
    /// # 示例
    /// ```ignore
    /// if let Some((succeeded, failed)) = error.partial_results() {
    ///     for status in succeeded {
    ///         println!("✓ {} 发送成功", status.phone_number);
    ///     }
    ///     for status in failed {
    ///         println!("✗ {} 发送失败: {}", status.phone_number, status.message);
    ///     }
    /// }
    /// ```
    pub fn partial_results(&self) -> Option<(&[SendStatus], &[SendStatus])> {
        match self {
            Self::PartialFailure { succeeded, failed } => Some((succeeded, failed)),
            _ => None,
        }
    }

    /// 消费错误并获取部分失败的详细数据(拥有所有权)
    ///
    /// 返回 `(成功列表, 失败列表)`,仅当错误为 `PartialFailure` 时返回 `Some`
    ///
    /// # 示例
    /// ```ignore
    /// match client.send_sms(request).await {
    ///     Err(e) => {
    ///         if let Some((succeeded, failed)) = e.into_partial_results() {
    ///             // 现在拥有了 Vec<SendStatus> 的所有权
    ///             process_results(succeeded, failed);
    ///         }
    ///     }
    ///     Ok(results) => { /* ... */ }
    /// }
    /// ```
    pub fn into_partial_results(self) -> Option<(Vec<SendStatus>, Vec<SendStatus>)> {
        match self {
            Self::PartialFailure { succeeded, failed } => Some((succeeded, failed)),
            _ => None,
        }
    }
}

pub type SmsResult<T> = Result<T, SmsError>;
