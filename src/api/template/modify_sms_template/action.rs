use crate::SmsClient;
use crate::SmsResult;
use crate::api::template::modify_sms_template::request::ModifySmsTemplateRequest;
use crate::api::template::modify_sms_template::response::ModifyTemplateStatus;

impl SmsClient {
    /// 修改短信模板
    pub async fn modify_sms_template(
        &self,
        request: ModifySmsTemplateRequest,
    ) -> SmsResult<ModifyTemplateStatus> {
        self.execute(request).await
    }
}
