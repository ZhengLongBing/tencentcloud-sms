use super::response::{DescribeSmsTemplateListResponse, DescribeTemplateStatus, ResponseBody};
use crate::SmsResult;
use crate::api::common::ApiRequest;
use crate::logging::{debug, error, info};
use serde::Serialize;
use typed_builder::TypedBuilder;
use validator::Validate;

#[derive(Debug, Clone, Serialize, TypedBuilder, Validate)]
#[serde(rename_all = "PascalCase")]
pub struct DescribeSmsTemplateListRequest {
    #[validate(length(min = 1, max = 10, message = "模板ID数组必须在1-10之间"))]
    #[builder(setter(transform = |ids: Vec<u64>| ids))]
    template_id_set: Vec<u64>,

    #[validate(range(max = 1, message = "国际类型必须为0或1"))]
    international: u8,
}

impl ApiRequest for DescribeSmsTemplateListRequest {
    type Response = DescribeSmsTemplateListResponse;
    type Output = Vec<DescribeTemplateStatus>;
    const ACTION: &'static str = "DescribeSmsTemplateList";

    fn parse_response(response_text: &str) -> SmsResult<Self::Response> {
        serde_json::from_str(response_text).map_err(Into::into)
    }

    fn handle_response(response: Self::Response) -> SmsResult<Self::Output> {
        match response.response {
            ResponseBody::Success(success) => {
                debug!("API 返回成功响应，request_id: {}", success.request_id);
                info!(
                    "查询到 {} 个模板",
                    success.describe_template_status_set.len()
                );
                Ok(success.describe_template_status_set)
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
