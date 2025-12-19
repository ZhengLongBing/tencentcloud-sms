use crate::api::common::ApiError;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct PullSmsReplyStatusResponse {
    pub response: ResponseBody,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum ResponseBody {
    Success(PullSmsReplyStatusSuccess),
    Error(ApiError),
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct PullSmsReplyStatusSuccess {
    pub pull_sms_reply_status_set: Vec<PullSmsReply>,
    pub request_id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct PullSmsReply {
    pub country_code: String,
    pub reply_content: String,
    pub subscriber_number: String,
    pub extend_code: String,
    pub reply_time: i64,
    pub phone_number: String,
    pub sign_name: String,
}
