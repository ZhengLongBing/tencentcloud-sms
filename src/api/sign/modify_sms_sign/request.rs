use super::response::{ModifySignStatus, ModifySmsSignResponse, ResponseBody};
use crate::SmsResult;
use crate::api::common::ApiRequest;
use crate::logging::{debug, error, info};
use serde::Serialize;
use typed_builder::TypedBuilder;
use validator::Validate;

#[derive(Debug, Clone, Serialize, TypedBuilder, Validate)]
#[serde(rename_all = "PascalCase")]
pub struct ModifySmsSignRequest {
    #[validate(range(min = 1, message = "SignId必须大于0"))]
    sign_id: u64,

    #[validate(length(min = 2, max = 12, message = "签名名称必须在2-12字符之间"))]
    #[builder(setter(transform = |name: impl Into<String>| name.into()))]
    sign_name: String,

    #[validate(range(max = 6, message = "签名类型必须在0-6之间"))]
    sign_type: u8,

    #[validate(range(max = 15, message = "证明类型必须在0-15之间"))]
    document_type: u8,

    #[validate(range(max = 1, message = "国际类型必须为0或1"))]
    international: u8,

    #[validate(range(max = 1, message = "签名用途必须为0或1"))]
    sign_purpose: u8,

    #[validate(length(min = 1, message = "证明图片不能为空"))]
    #[builder(setter(transform = |img: impl Into<String>| img.into()))]
    proof_image: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(default, setter(transform = |img: impl Into<String>| Some(img.into())))]
    commission_image: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(default, setter(transform = |r: impl Into<String>| Some(r.into())))]
    remark: Option<String>,
}

impl ApiRequest for ModifySmsSignRequest {
    type Response = ModifySmsSignResponse;
    type Output = ModifySignStatus;

    const ACTION: &'static str = "ModifySmsSign";

    fn parse_response(response_text: &str) -> SmsResult<Self::Response> {
        serde_json::from_str(response_text).map_err(Into::into)
    }

    fn handle_response(response: Self::Response) -> SmsResult<Self::Output> {
        match response.response {
            ResponseBody::Success(success) => {
                debug!("API 返回成功响应，request_id: {}", success.request_id);
                info!("签名修改成功");
                Ok(success.add_sign_status)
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
