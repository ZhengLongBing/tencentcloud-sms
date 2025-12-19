use crate::SmsClient;
use crate::SmsResult;
use crate::api::sign::add_sms_sign::request::AddSmsSignRequest;
use crate::api::sign::add_sms_sign::response::AddSignStatus;

impl SmsClient {
    /// 添加短信签名
    ///
    /// # 参数
    /// - `request`: 添加签名请求
    ///
    /// # 返回
    /// 成功时返回签名状态信息
    ///
    /// # 注意
    /// 个人认证用户不支持使用API添加签名，请使用控制台
    pub async fn add_sms_sign(&self, request: AddSmsSignRequest) -> SmsResult<AddSignStatus> {
        self.execute(request).await
    }
}
