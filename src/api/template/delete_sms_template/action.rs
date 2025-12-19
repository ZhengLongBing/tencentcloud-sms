use crate::SmsClient;
use crate::SmsResult;
use crate::api::template::delete_sms_template::request::DeleteSmsTemplateRequest;
use crate::api::template::delete_sms_template::response::DeleteTemplateStatus;

impl SmsClient {
    /// 删除短信模板
    pub async fn delete_sms_template(
        &self,
        request: DeleteSmsTemplateRequest,
    ) -> SmsResult<DeleteTemplateStatus> {
        self.execute(request).await
    }
}
