use crate::api::common::ApiError;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct DescribePhoneNumberInfoResponse {
    pub response: ResponseBody,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum ResponseBody {
    Success(DescribePhoneNumberInfoSuccess),
    Error(ApiError),
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct DescribePhoneNumberInfoSuccess {
    pub phone_number_info_set: Vec<PhoneNumberInfo>,
    pub request_id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct PhoneNumberInfo {
    pub code: String,
    pub message: String,
    pub nation_code: String,
    pub subscriber_number: String,
    pub phone_number: String,
    pub iso_code: String,
    pub iso_name: String,
}
