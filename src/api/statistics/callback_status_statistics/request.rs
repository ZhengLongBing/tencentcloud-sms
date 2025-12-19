use super::response::{CallbackStatistics, CallbackStatusStatisticsResponse, ResponseBody};
use crate::SmsResult;
use crate::api::common::ApiRequest;
use crate::logging::{debug, error, info};
use serde::Serialize;
use typed_builder::TypedBuilder;
use validator::Validate;

#[derive(Debug, Clone, Serialize, TypedBuilder, Validate)]
#[serde(rename_all = "PascalCase")]
pub struct CallbackStatusStatisticsRequest {
    #[validate(range(min = 1, message = "StartDateTime必须大于0"))]
    start_date_time: u64,

    #[validate(range(min = 1, message = "EndDataTime必须大于0"))]
    end_data_time: u64,

    #[validate(length(min = 1, message = "SmsSdkAppId不能为空"))]
    #[builder(setter(transform = |id: impl Into<String>| id.into()))]
    sms_sdk_app_id: String,

    #[validate(range(min = 1, message = "Limit必须大于0"))]
    limit: u32,

    #[validate(range(min = 0, message = "Offset不能为负数"))]
    #[builder(default = 0)]
    offset: u32,
}

impl ApiRequest for CallbackStatusStatisticsRequest {
    type Response = CallbackStatusStatisticsResponse;
    type Output = CallbackStatistics;
    const ACTION: &'static str = "CallbackStatusStatistics";

    fn parse_response(response_text: &str) -> SmsResult<Self::Response> {
        serde_json::from_str(response_text).map_err(Into::into)
    }

    fn handle_response(response: Self::Response) -> SmsResult<Self::Output> {
        match response.response {
            ResponseBody::Success(success) => {
                debug!("API 返回成功响应，request_id: {}", success.request_id);
                info!("回执统计成功");
                Ok(success.callback_status_statistics)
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
