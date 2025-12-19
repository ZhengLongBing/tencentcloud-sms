use crate::SmsError;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use validator::Validate;

/// 超时时间倍数常量，用于计算总超时时间
pub const TIMEOUT_MULTIPLIER: u32 = 3;

/// API 通用错误响应
#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ApiError {
    pub error: ErrorDetail,
    pub request_id: String,
}

/// 错误详情
#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ErrorDetail {
    pub code: String,
    pub message: String,
}

/// 根据错误码将腾讯云错误分类为不同的 SmsError 类型
pub fn classify_error(code: &str, message: &str, request_id: String) -> SmsError {
    match code {
        // 认证错误
        c if c.starts_with("AuthFailure") => SmsError::Authentication {
            code: code.to_string(),
            message: message.to_string(),
            request_id,
        },
        // 参数错误
        c if c.starts_with("InvalidParameter") => SmsError::InvalidParameter {
            code: code.to_string(),
            message: message.to_string(),
            request_id,
        },
        // 频率限制 - 单号30秒限制
        "LimitExceeded.PhoneNumberThirtySecondLimit" => SmsError::RateLimited {
            code: code.to_string(),
            message: message.to_string(),
            retry_after: Some(Duration::from_secs(30)),
            request_id,
        },
        // 频率限制 - 单号1小时限制
        "LimitExceeded.PhoneNumberOneHourLimit" => SmsError::RateLimited {
            code: code.to_string(),
            message: message.to_string(),
            retry_after: Some(Duration::from_secs(3600)),
            request_id,
        },
        // 其他频率限制
        c if c.starts_with("LimitExceeded") || c.starts_with("RequestLimitExceeded") => {
            SmsError::RateLimited {
                code: code.to_string(),
                message: message.to_string(),
                retry_after: Some(Duration::from_secs(1)),
                request_id,
            }
        }
        // 余额不足
        "FailedOperation.InsufficientBalanceInSmsPackage" => SmsError::InsufficientBalance {
            code: code.to_string(),
            message: message.to_string(),
            request_id,
        },
        // 内部错误 (可重试)
        c if c.starts_with("InternalError") => SmsError::Internal {
            code: code.to_string(),
            message: message.to_string(),
            request_id,
        },
        // 其他业务错误 (不可重试)
        _ => SmsError::Business {
            code: code.to_string(),
            message: message.to_string(),
            request_id,
        },
    }
}

/// API 请求 trait，所有 API 请求类型都需要实现此 trait
pub trait ApiRequest: Serialize + Validate {
    /// 响应类型
    type Response;
    /// 最终输出类型
    type Output;

    /// API Action 名称
    const ACTION: &'static str;

    /// 将响应体转换为具体的响应类型
    fn parse_response(response_text: &str) -> crate::SmsResult<Self::Response>;

    /// 处理响应，从响应中提取结果或错误
    fn handle_response(response: Self::Response) -> crate::SmsResult<Self::Output>;
}
