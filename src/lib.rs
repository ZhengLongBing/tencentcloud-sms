mod api;
mod client;
mod config;
mod credential;
mod error;
mod logging;
mod signature;

// 导出公共API
pub use client::SmsClient;
pub use config::{ClientConfig, Endpoint, Region, RetryConfig};
pub use credential::Credential;
pub use error::{SmsError, SmsResult};

// 导出 API 请求和响应类型
pub use api::send_sms::request::SendSmsRequest;
pub use api::send_sms::response::{SendSmsResponse, SendStatus, SmsStatusCode};

pub use api::pull_sms_status::pull_sms_send_status::request::PullSmsSendStatusRequest;
pub use api::pull_sms_status::pull_sms_send_status::response::{
    PullSmsSendStatusResponse, PullSmsStatus,
};

pub use api::pull_sms_status::pull_sms_send_status_by_phone_number::request::PullSmsSendStatusByPhoneNumberRequest;

pub use api::pull_sms_status::pull_sms_reply_status::request::PullSmsReplyStatusRequest;
pub use api::pull_sms_status::pull_sms_reply_status::response::{
    PullSmsReply, PullSmsReplyStatusResponse,
};

pub use api::pull_sms_status::pull_sms_reply_status_by_phone_number::request::PullSmsReplyStatusByPhoneNumberRequest;

// 导出 Template API
pub use api::template::add_sms_template::request::AddSmsTemplateRequest;
pub use api::template::add_sms_template::response::{AddSmsTemplateResponse, AddTemplateStatus};

pub use api::template::modify_sms_template::request::ModifySmsTemplateRequest;
pub use api::template::modify_sms_template::response::{
    ModifySmsTemplateResponse, ModifyTemplateStatus,
};

pub use api::template::delete_sms_template::request::DeleteSmsTemplateRequest;
pub use api::template::delete_sms_template::response::{
    DeleteSmsTemplateResponse, DeleteTemplateStatus,
};

pub use api::template::describe_sms_template_list::request::DescribeSmsTemplateListRequest;
pub use api::template::describe_sms_template_list::response::{
    DescribeSmsTemplateListResponse, DescribeTemplateStatus,
};

// 导出 Statistics API
pub use api::statistics::send_status_statistics::request::SendStatusStatisticsRequest;
pub use api::statistics::send_status_statistics::response::{
    SendStatistics, SendStatusStatisticsResponse,
};

pub use api::statistics::callback_status_statistics::request::CallbackStatusStatisticsRequest;
pub use api::statistics::callback_status_statistics::response::{
    CallbackStatistics, CallbackStatusStatisticsResponse,
};

pub use api::statistics::sms_packages_statistics::request::SmsPackagesStatisticsRequest;
pub use api::statistics::sms_packages_statistics::response::{
    SmsPackageInfo, SmsPackagesStatisticsResponse,
};

// 导出 Sign API
pub use api::sign::add_sms_sign::request::AddSmsSignRequest;
pub use api::sign::add_sms_sign::response::{AddSignStatus, AddSmsSignResponse};

pub use api::sign::modify_sms_sign::request::ModifySmsSignRequest;
pub use api::sign::modify_sms_sign::response::{ModifySignStatus, ModifySmsSignResponse};

pub use api::sign::delete_sms_sign::request::DeleteSmsSignRequest;
pub use api::sign::delete_sms_sign::response::{DeleteSignStatus, DeleteSmsSignResponse};

pub use api::sign::describe_sms_sign_list::request::DescribeSmsSignListRequest;
pub use api::sign::describe_sms_sign_list::response::{
    DescribeSignStatus, DescribeSmsSignListResponse,
};

// 导出 Other API
pub use api::other::describe_phone_number_info::request::DescribePhoneNumberInfoRequest;
pub use api::other::describe_phone_number_info::response::{
    DescribePhoneNumberInfoResponse, PhoneNumberInfo,
};

pub use api::other::report_conversion::request::ReportConversionRequest;
pub use api::other::report_conversion::response::{
    ReportConversionResponse, ReportConversionStatus,
};
