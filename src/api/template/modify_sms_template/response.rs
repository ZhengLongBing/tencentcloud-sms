// 复用 AddSmsTemplate 的响应类型
pub use crate::api::template::add_sms_template::response::{
    AddSmsTemplateResponse as ModifySmsTemplateResponse, AddTemplateStatus as ModifyTemplateStatus,
    ResponseBody,
};
