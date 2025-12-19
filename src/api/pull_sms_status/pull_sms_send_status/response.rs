use crate::api::common::ApiError;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct PullSmsSendStatusResponse {
    pub response: ResponseBody,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum ResponseBody {
    Success(PullSmsSendStatusSuccess),
    Error(ApiError),
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct PullSmsSendStatusSuccess {
    pub pull_sms_send_status_set: Vec<PullSmsStatus>,
    pub request_id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct PullSmsStatus {
    pub description: String,
    pub country_code: String,
    pub subscriber_number: String,
    pub phone_number: String,
    pub serial_no: String,
    pub report_status: String,
    pub user_receive_time: i64,
    pub session_context: String,
}

impl PullSmsStatus {
    pub fn is_success(&self) -> bool {
        self.report_status == "SUCCESS"
    }
}
