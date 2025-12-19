use crate::api::common::ApiError;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct CallbackStatusStatisticsResponse {
    pub response: ResponseBody,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum ResponseBody {
    Success(CallbackStatusStatisticsSuccess),
    Error(ApiError),
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct CallbackStatusStatisticsSuccess {
    pub callback_status_statistics: CallbackStatistics,
    pub request_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct CallbackStatistics {
    pub callback_count: u64,
    pub request_success_count: u64,
    pub callback_fail_count: u64,
    pub callback_success_count: u64,
    pub internal_error_count: u64,
    pub invalid_number_count: u64,
    pub shutdown_error_count: u64,
    pub black_list_count: u64,
    pub frequency_limit_count: u64,
}
