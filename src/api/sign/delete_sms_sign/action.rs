use crate::SmsClient;
use crate::SmsResult;
use crate::api::sign::delete_sms_sign::request::DeleteSmsSignRequest;
use crate::api::sign::delete_sms_sign::response::DeleteSignStatus;

impl SmsClient {
    /// 删除短信签名
    ///
    /// # 参数
    /// - `request`: 删除签名请求
    ///
    /// # 返回
    /// 成功时返回删除状态信息
    ///
    /// # 注意
    /// 个人认证用户不支持使用API删除签名
    pub async fn delete_sms_sign(
        &self,
        request: DeleteSmsSignRequest,
    ) -> SmsResult<DeleteSignStatus> {
        self.execute(request).await
    }
}
