use crate::SmsClient;
use crate::SmsResult;
use crate::api::sign::modify_sms_sign::request::ModifySmsSignRequest;
use crate::api::sign::modify_sms_sign::response::ModifySignStatus;

impl SmsClient {
    /// 修改短信签名
    ///
    /// # 参数
    /// - `request`: 修改签名请求
    ///
    /// # 返回
    /// 成功时返回签名状态信息
    ///
    /// # 注意
    /// 个人认证用户不支持使用API修改签名
    pub async fn modify_sms_sign(
        &self,
        request: ModifySmsSignRequest,
    ) -> SmsResult<ModifySignStatus> {
        self.execute(request).await
    }
}
