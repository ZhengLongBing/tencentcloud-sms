use crate::api::common::ApiError;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct DeleteSmsSignResponse {
    pub response: ResponseBody,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum ResponseBody {
    Success(DeleteSmsSignSuccess),
    Error(ApiError),
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct DeleteSmsSignSuccess {
    pub delete_sign_status: DeleteSignStatus,
    pub request_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct DeleteSignStatus {
    pub delete_status: String,
    pub delete_time: i64,
}
