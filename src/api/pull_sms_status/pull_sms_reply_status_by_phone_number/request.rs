use super::response::{PullSmsReply, PullSmsReplyStatusResponse, ResponseBody};
use crate::SmsResult;
use crate::api::common::ApiRequest;
use crate::logging::{debug, error, info};
use serde::Serialize;
use typed_builder::TypedBuilder;
use validator::Validate;

#[derive(Debug, Clone, Serialize, TypedBuilder, Validate)]
#[serde(rename_all = "PascalCase")]
pub struct PullSmsReplyStatusByPhoneNumberRequest {
    #[validate(range(min = 1, message = "SendDateTime必须大于0"))]
    send_date_time: i64,

    #[validate(range(min = 0, message = "Offset不能为负数"))]
    #[builder(default = 0)]
    offset: u32,

    #[validate(range(min = 1, max = 100, message = "Limit必须在1-100之间"))]
    #[builder(default = 10)]
    limit: u32,

    #[validate(length(min = 1, message = "PhoneNumber不能为空"))]
    #[builder(setter(transform = |phone: impl Into<String>| phone.into()))]
    phone_number: String,

    #[validate(length(min = 1, message = "SmsSdkAppId不能为空"))]
    #[builder(setter(transform = |id: impl Into<String>| id.into()))]
    sms_sdk_app_id: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(default, setter(strip_option))]
    end_date_time: Option<i64>,
}

impl ApiRequest for PullSmsReplyStatusByPhoneNumberRequest {
    type Response = PullSmsReplyStatusResponse;
    type Output = Vec<PullSmsReply>;

    const ACTION: &'static str = "PullSmsReplyStatusByPhoneNumber";

    fn parse_response(response_text: &str) -> SmsResult<Self::Response> {
        serde_json::from_str(response_text).map_err(Into::into)
    }

    fn handle_response(response: Self::Response) -> SmsResult<Self::Output> {
        match response.response {
            ResponseBody::Success(success) => {
                debug!("API 返回成功响应，request_id: {}", success.request_id);
                info!(
                    "拉取到 {} 条回复记录",
                    success.pull_sms_reply_status_set.len()
                );
                Ok(success.pull_sms_reply_status_set)
            }
            ResponseBody::Error(api_error) => {
                error!(
                    "API 返回错误响应，request_id: {}, 错误码: {}",
                    api_error.request_id, api_error.error.code
                );
                Err(crate::api::common::classify_error(
                    &api_error.error.code,
                    &api_error.error.message,
                    api_error.request_id,
                ))
            }
        }
    }
}
