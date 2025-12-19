use crate::SmsClient;
use crate::SmsResult;
use crate::api::sign::describe_sms_sign_list::request::DescribeSmsSignListRequest;
use crate::api::sign::describe_sms_sign_list::response::DescribeSignStatus;

impl SmsClient {
    /// 查询短信签名状态
    ///
    /// # 参数
    /// - `request`: 查询签名请求
    ///
    /// # 返回
    /// 成功时返回签名状态列表
    pub async fn describe_sms_sign_list(
        &self,
        request: DescribeSmsSignListRequest,
    ) -> SmsResult<Vec<DescribeSignStatus>> {
        self.execute(request).await
    }
}
