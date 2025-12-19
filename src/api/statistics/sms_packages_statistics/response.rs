use crate::api::common::ApiError;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct SmsPackagesStatisticsResponse {
    pub response: ResponseBody,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum ResponseBody {
    Success(SmsPackagesStatisticsSuccess),
    Error(ApiError),
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct SmsPackagesStatisticsSuccess {
    pub sms_packages_statistics_set: Vec<SmsPackageInfo>,
    pub request_id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct SmsPackageInfo {
    pub package_create_time: i64,
    pub package_effective_time: i64,
    pub package_expired_time: i64,
    pub amount_of_package: u64,
    pub type_of_package: u8,
    pub package_id: u64,
    pub current_usage: u64,
}
