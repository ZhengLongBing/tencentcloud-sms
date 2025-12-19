use crate::SmsClient;
use crate::SmsResult;
use crate::api::template::add_sms_template::request::AddSmsTemplateRequest;
use crate::api::template::add_sms_template::response::AddTemplateStatus;

impl SmsClient {
    /// 添加短信模板
    pub async fn add_sms_template(
        &self,
        request: AddSmsTemplateRequest,
    ) -> SmsResult<AddTemplateStatus> {
        self.execute(request).await
    }
}
