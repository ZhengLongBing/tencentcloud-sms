use super::response::{DescribePhoneNumberInfoResponse, PhoneNumberInfo, ResponseBody};
use crate::SmsResult;
use crate::api::common::ApiRequest;
use crate::logging::{debug, error, info};
use serde::Serialize;
use typed_builder::TypedBuilder;
use validator::Validate;

#[derive(Debug, Clone, Serialize, TypedBuilder, Validate)]
#[serde(rename_all = "PascalCase")]
pub struct DescribePhoneNumberInfoRequest {
    #[validate(length(min = 1, max = 200, message = "手机号数量必须在1-200之间"))]
    #[builder(setter(transform = |phones: Vec<impl Into<String>>| phones.into_iter().map(Into::into).collect()))]
    phone_number_set: Vec<String>,
}

impl ApiRequest for DescribePhoneNumberInfoRequest {
    type Response = DescribePhoneNumberInfoResponse;
    type Output = Vec<PhoneNumberInfo>;
    const ACTION: &'static str = "DescribePhoneNumberInfo";

    fn parse_response(response_text: &str) -> SmsResult<Self::Response> {
        serde_json::from_str(response_text).map_err(Into::into)
    }

    fn handle_response(response: Self::Response) -> SmsResult<Self::Output> {
        match response.response {
            ResponseBody::Success(success) => {
                debug!("API 返回成功响应，request_id: {}", success.request_id);
                info!("查询到 {} 个号码信息", success.phone_number_info_set.len());
                Ok(success.phone_number_info_set)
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
