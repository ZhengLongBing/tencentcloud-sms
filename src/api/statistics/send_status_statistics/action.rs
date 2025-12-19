use crate::SmsClient;
use crate::SmsResult;
use crate::api::statistics::send_status_statistics::request::SendStatusStatisticsRequest;
use crate::api::statistics::send_status_statistics::response::SendStatistics;

impl SmsClient {
    /// 发送短信数据统计
    pub async fn send_status_statistics(
        &self,
        request: SendStatusStatisticsRequest,
    ) -> SmsResult<SendStatistics> {
        self.execute(request).await
    }
}
