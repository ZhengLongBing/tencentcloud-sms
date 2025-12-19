use super::response::{ReportConversionResponse, ReportConversionStatus, ResponseBody};
use crate::SmsResult;
use crate::api::common::ApiRequest;
use crate::logging::{debug, error, info};
use serde::Serialize;
use typed_builder::TypedBuilder;
use validator::Validate;

#[derive(Debug, Clone, Serialize, TypedBuilder, Validate)]
#[serde(rename_all = "PascalCase")]
pub struct ReportConversionRequest {
    #[validate(length(min = 1, message = "SmsSdkAppId不能为空"))]
    #[builder(setter(transform = |id: impl Into<String>| id.into()))]
    sms_sdk_app_id: String,

    #[validate(length(min = 1, message = "SerialNo不能为空"))]
    #[builder(setter(transform = |sn: impl Into<String>| sn.into()))]
    serial_no: String,

    #[validate(range(min = 1, message = "ConversionTime必须大于0"))]
    conversion_time: i64,
}

impl ApiRequest for ReportConversionRequest {
    type Response = ReportConversionResponse;
    type Output = ReportConversionStatus;
    const ACTION: &'static str = "ReportConversion";

    fn parse_response(response_text: &str) -> SmsResult<Self::Response> {
        serde_json::from_str(response_text).map_err(Into::into)
    }

    fn handle_response(response: Self::Response) -> SmsResult<Self::Output> {
        match response.response {
            ResponseBody::Success(success) => {
                debug!("API 返回成功响应，request_id: {}", success.request_id);
                info!("转化率上报成功");
                Ok(success.report_conversion_status)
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
