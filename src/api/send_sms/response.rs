use crate::api::common::ApiError;
use serde::Deserialize;
use std::fmt;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct SendSmsResponse {
    pub response: ResponseBody,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum ResponseBody {
    Success(SendSmsSuccess),
    Error(ApiError),
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct SendSmsSuccess {
    pub send_status_set: Vec<SendStatus>,
    pub request_id: String,
}

/// 短信发送状态码
///
/// 表示单个手机号的短信发送结果状态
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(from = "String")]
pub enum SmsStatusCode {
    /// 发送成功
    Ok,
    /// 参数错误
    InvalidParameter,
    /// 手机号格式错误
    InvalidPhoneNumber,
    /// 频率限制
    LimitExceeded,
    /// 余额不足
    InsufficientBalance,
    /// 其他错误(包含原始错误码)
    Other(String),
}

impl From<String> for SmsStatusCode {
    fn from(s: String) -> Self {
        match s.as_str() {
            "Ok" => Self::Ok,
            code if code.starts_with("InvalidParameter") => Self::InvalidParameter,
            code if code.contains("PhoneNumber") && code.starts_with("Invalid") => {
                Self::InvalidPhoneNumber
            }
            code if code.starts_with("LimitExceeded") => Self::LimitExceeded,
            code if code.contains("InsufficientBalance") => Self::InsufficientBalance,
            _ => Self::Other(s),
        }
    }
}

impl fmt::Display for SmsStatusCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl SmsStatusCode {
    /// 返回原始的错误码字符串(如果是 Other 变体)
    pub fn as_str(&self) -> &str {
        match self {
            Self::Ok => "Ok",
            Self::InvalidParameter => "InvalidParameter",
            Self::InvalidPhoneNumber => "InvalidPhoneNumber",
            Self::LimitExceeded => "LimitExceeded",
            Self::InsufficientBalance => "InsufficientBalance",
            Self::Other(s) => s.as_str(),
        }
    }

    /// 判断是否为成功状态
    pub fn is_success(&self) -> bool {
        matches!(self, Self::Ok)
    }

    /// 转换为 String(用于需要 String 类型的场景)
    pub fn to_string_owned(&self) -> String {
        self.as_str().to_string()
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct SendStatus {
    pub serial_no: String,
    pub phone_number: String,
    pub fee: u32,
    pub session_context: String,

    /// 发送状态码
    pub code: SmsStatusCode,

    /// 状态描述信息
    pub message: String,
    pub iso_code: String,
}

impl SendStatus {
    /// 判断是否发送成功
    pub fn is_success(&self) -> bool {
        self.code.is_success()
    }

    /// 判断是否因频率限制失败
    pub fn is_rate_limited(&self) -> bool {
        self.code == SmsStatusCode::LimitExceeded
    }

    /// 判断是否因手机号无效失败
    pub fn is_invalid_number(&self) -> bool {
        self.code == SmsStatusCode::InvalidPhoneNumber
    }
}
