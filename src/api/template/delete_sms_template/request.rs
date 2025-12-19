use super::response::{DeleteSmsTemplateResponse, DeleteTemplateStatus, ResponseBody};
use crate::SmsResult;
use crate::api::common::ApiRequest;
use crate::logging::{debug, error, info};
use serde::Serialize;
use typed_builder::TypedBuilder;
use validator::Validate;

#[derive(Debug, Clone, Serialize, TypedBuilder, Validate)]
#[serde(rename_all = "PascalCase")]
pub struct DeleteSmsTemplateRequest {
    #[validate(range(min = 1, message = "TemplateId必须大于0"))]
    template_id: u64,
}

impl ApiRequest for DeleteSmsTemplateRequest {
    type Response = DeleteSmsTemplateResponse;
    type Output = DeleteTemplateStatus;
    const ACTION: &'static str = "DeleteSmsTemplate";

    fn parse_response(response_text: &str) -> SmsResult<Self::Response> {
        serde_json::from_str(response_text).map_err(Into::into)
    }

    fn handle_response(response: Self::Response) -> SmsResult<Self::Output> {
        match response.response {
            ResponseBody::Success(success) => {
                debug!("API 返回成功响应，request_id: {}", success.request_id);
                info!("模板删除成功");
                Ok(success.delete_template_status)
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
