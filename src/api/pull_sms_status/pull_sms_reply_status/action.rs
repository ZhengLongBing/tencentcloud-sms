use crate::SmsClient;
use crate::SmsResult;
use crate::api::pull_sms_status::pull_sms_reply_status::request::PullSmsReplyStatusRequest;
use crate::api::pull_sms_status::pull_sms_reply_status::response::PullSmsReply;

impl SmsClient {
    /// 拉取短信回复状态
    ///
    /// # 参数
    /// - `request`: 拉取请求
    ///
    /// # 返回
    /// 成功时返回短信回复状态列表
    pub async fn pull_sms_reply_status(
        &self,
        request: PullSmsReplyStatusRequest,
    ) -> SmsResult<Vec<PullSmsReply>> {
        self.execute(request).await
    }
}
