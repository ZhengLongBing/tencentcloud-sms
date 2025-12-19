use crate::SmsClient;
use crate::SmsResult;
use crate::api::statistics::callback_status_statistics::request::CallbackStatusStatisticsRequest;
use crate::api::statistics::callback_status_statistics::response::CallbackStatistics;

impl SmsClient {
    /// 回执数据统计
    pub async fn callback_status_statistics(
        &self,
        request: CallbackStatusStatisticsRequest,
    ) -> SmsResult<CallbackStatistics> {
        self.execute(request).await
    }
}
