use super::response::{AddSmsTemplateResponse, AddTemplateStatus, ResponseBody};
use crate::SmsResult;
use crate::api::common::ApiRequest;
use crate::logging::{debug, error, info};
use serde::Serialize;
use typed_builder::TypedBuilder;
use validator::Validate;

#[derive(Debug, Clone, Serialize, TypedBuilder, Validate)]
#[serde(rename_all = "PascalCase")]
pub struct AddSmsTemplateRequest {
    #[validate(length(min = 1, max = 30, message = "模板名称必须在1-30字符之间"))]
    #[builder(setter(transform = |name: impl Into<String>| name.into()))]
    template_name: String,

    #[validate(length(min = 1, message = "模板内容不能为空"))]
    #[builder(setter(transform = |content: impl Into<String>| content.into()))]
    template_content: String,

    #[validate(range(max = 1, message = "短信类型必须为0或1"))]
    sms_type: u8,

    #[validate(range(max = 1, message = "国际类型必须为0或1"))]
    international: u8,

    #[validate(length(min = 1, max = 100, message = "备注必须在1-100字符之间"))]
    #[builder(setter(transform = |r: impl Into<String>| r.into()))]
    remark: String,
}

impl ApiRequest for AddSmsTemplateRequest {
    type Response = AddSmsTemplateResponse;
    type Output = AddTemplateStatus;

    const ACTION: &'static str = "AddSmsTemplate";

    fn parse_response(response_text: &str) -> SmsResult<Self::Response> {
        serde_json::from_str(response_text).map_err(Into::into)
    }

    fn handle_response(response: Self::Response) -> SmsResult<Self::Output> {
        match response.response {
            ResponseBody::Success(success) => {
                debug!("API 返回成功响应，request_id: {}", success.request_id);
                info!(
                    "模板添加成功，模板ID: {}",
                    success.add_template_status.template_id
                );
                Ok(success.add_template_status)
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
