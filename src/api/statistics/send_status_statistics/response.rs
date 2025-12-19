use crate::api::common::ApiError;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct SendStatusStatisticsResponse {
    pub response: ResponseBody,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum ResponseBody {
    Success(SendStatusStatisticsSuccess),
    Error(ApiError),
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct SendStatusStatisticsSuccess {
    pub send_status_statistics: SendStatistics,
    pub request_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct SendStatistics {
    pub fee_count: u64,
    pub request_count: u64,
    pub request_success_count: u64,
}
