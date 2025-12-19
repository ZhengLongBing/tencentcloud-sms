use crate::SmsClient;
use crate::SmsResult;
use crate::api::pull_sms_status::pull_sms_reply_status_by_phone_number::request::PullSmsReplyStatusByPhoneNumberRequest;
use crate::api::pull_sms_status::pull_sms_reply_status_by_phone_number::response::PullSmsReply;

impl SmsClient {
    /// 拉取单个号码短信回复状态
    ///
    /// # 参数
    /// - `request`: 拉取请求
    ///
    /// # 返回
    /// 成功时返回指定号码的短信回复状态列表
    pub async fn pull_sms_reply_status_by_phone_number(
        &self,
        request: PullSmsReplyStatusByPhoneNumberRequest,
    ) -> SmsResult<Vec<PullSmsReply>> {
        self.execute(request).await
    }
}
