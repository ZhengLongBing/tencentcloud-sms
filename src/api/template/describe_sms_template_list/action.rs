use crate::SmsClient;
use crate::SmsResult;
use crate::api::template::describe_sms_template_list::request::DescribeSmsTemplateListRequest;
use crate::api::template::describe_sms_template_list::response::DescribeTemplateStatus;

impl SmsClient {
    /// 查询短信模板状态
    pub async fn describe_sms_template_list(
        &self,
        request: DescribeSmsTemplateListRequest,
    ) -> SmsResult<Vec<DescribeTemplateStatus>> {
        self.execute(request).await
    }
}
