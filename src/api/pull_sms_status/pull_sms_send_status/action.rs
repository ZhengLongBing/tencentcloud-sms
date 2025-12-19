use crate::SmsClient;
use crate::SmsResult;
use crate::api::pull_sms_status::pull_sms_send_status::request::PullSmsSendStatusRequest;
use crate::api::pull_sms_status::pull_sms_send_status::response::PullSmsStatus;

impl SmsClient {
    /// 拉取短信下发状态
    ///
    /// # 参数
    /// - `request`: 拉取请求
    ///
    /// # 返回
    /// 成功时返回短信下发状态列表
    pub async fn pull_sms_send_status(
        &self,
        request: PullSmsSendStatusRequest,
    ) -> SmsResult<Vec<PullSmsStatus>> {
        self.execute(request).await
    }
}
