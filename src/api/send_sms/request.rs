use super::response::{ResponseBody, SendSmsResponse, SendStatus};
use crate::api::common::ApiRequest;
use crate::logging::{debug, error, info, warn};
use crate::{SmsError, SmsResult};
use serde::Serialize;
use typed_builder::TypedBuilder;
use validator::Validate;

#[derive(Debug, Clone, Serialize, TypedBuilder, Validate)]
#[serde(rename_all = "PascalCase")]
pub struct SendSmsRequest {
    #[validate(length(min = 1, max = 200, message = "手机号数量必须在1-200之间"))]
    #[builder(setter(transform = |phones: Vec<impl Into<String>>| phones.into_iter().map(Into::into).collect()))]
    phone_number_set: Vec<String>,

    #[validate(length(min = 1, message = "SmsSdkAppId不能为空"))]
    #[builder(setter(transform = |id: impl Into<String>| id.into()))]
    sms_sdk_app_id: String,

    #[validate(length(min = 1, message = "TemplateId不能为空"))]
    #[builder(setter(transform = |id: impl Into<String>| id.into()))]
    template_id: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(default, setter(transform = |s: impl Into<String>| Some(s.into())))]
    sign_name: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(default, setter(transform = |params: Vec<impl Into<String>>| Some(params.into_iter().map(Into::into).collect())))]
    template_param_set: Option<Vec<String>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(default, setter(transform = |s: impl Into<String>| Some(s.into())))]
    extend_code: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(default, setter(transform = |s: impl Into<String>| Some(s.into())))]
    session_context: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(default, setter(transform = |s: impl Into<String>| Some(s.into())))]
    sender_id: Option<String>,
}

impl ApiRequest for SendSmsRequest {
    type Response = SendSmsResponse;
    type Output = Vec<SendStatus>;

    const ACTION: &'static str = "SendSms";

    fn parse_response(response_text: &str) -> SmsResult<Self::Response> {
        serde_json::from_str(response_text).map_err(Into::into)
    }

    fn handle_response(response: Self::Response) -> SmsResult<Self::Output> {
        match response.response {
            ResponseBody::Success(success) => {
                let request_id = success.request_id.clone();
                debug!("API 返回成功响应，request_id: {}", request_id);

                // 分离成功和失败的号码
                let (succeeded, failed): (Vec<_>, Vec<_>) = success
                    .send_status_set
                    .into_iter()
                    .partition(|s| s.is_success());

                if failed.is_empty() {
                    // 全部成功
                    info!("所有号码发送成功，数量: {}", succeeded.len());
                    Ok(succeeded)
                } else if succeeded.is_empty() {
                    // 全部失败,返回第一个错误
                    let first_error = &failed[0];
                    warn!("所有号码发送失败，错误码: {}", first_error.code);
                    Err(SmsError::Business {
                        code: first_error.code.to_string_owned(),
                        message: first_error.message.clone(),
                        request_id,
                    })
                } else {
                    // 部分失败
                    warn!(
                        "部分号码发送失败，成功: {}, 失败: {}",
                        succeeded.len(),
                        failed.len()
                    );
                    Err(SmsError::PartialFailure { succeeded, failed })
                }
            }
            ResponseBody::Error(api_error) => {
                // API级别错误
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
