use crate::api::common::ApiError;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct AddSmsTemplateResponse {
    pub response: ResponseBody,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum ResponseBody {
    Success(AddSmsTemplateSuccess),
    Error(ApiError),
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct AddSmsTemplateSuccess {
    pub add_template_status: AddTemplateStatus,
    pub request_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct AddTemplateStatus {
    pub template_id: String,
}
