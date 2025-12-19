use crate::api::common::ApiError;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct DescribeSmsSignListResponse {
    pub response: ResponseBody,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum ResponseBody {
    Success(DescribeSmsSignListSuccess),
    Error(ApiError),
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct DescribeSmsSignListSuccess {
    pub describe_sign_list_status_set: Vec<DescribeSignStatus>,
    pub request_id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct DescribeSignStatus {
    pub sign_id: u64,
    pub international: u8,
    pub status_code: i32,
    pub review_reply: String,
    pub sign_name: String,
    pub create_time: i64,
}
