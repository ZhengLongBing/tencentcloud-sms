use crate::SmsClient;
use crate::SmsResult;
use crate::api::pull_sms_status::pull_sms_send_status_by_phone_number::request::PullSmsSendStatusByPhoneNumberRequest;
use crate::api::pull_sms_status::pull_sms_send_status_by_phone_number::response::PullSmsStatus;

impl SmsClient {
    /// 拉取单个号码短信下发状态
    ///
    /// # 参数
    /// - `request`: 拉取请求
    ///
    /// # 返回
    /// 成功时返回指定号码的短信下发状态列表
    pub async fn pull_sms_send_status_by_phone_number(
        &self,
        request: PullSmsSendStatusByPhoneNumberRequest,
    ) -> SmsResult<Vec<PullSmsStatus>> {
        self.execute(request).await
    }
}
