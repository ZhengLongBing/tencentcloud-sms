use crate::api::common::ApiError;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct DescribeSmsTemplateListResponse {
    pub response: ResponseBody,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum ResponseBody {
    Success(DescribeSmsTemplateListSuccess),
    Error(ApiError),
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct DescribeSmsTemplateListSuccess {
    pub describe_template_status_set: Vec<DescribeTemplateStatus>,
    pub request_id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct DescribeTemplateStatus {
    pub template_id: u64,
    pub international: u8,
    pub status_code: i32,
    pub review_reply: String,
    pub template_name: String,
    pub create_time: i64,
}
