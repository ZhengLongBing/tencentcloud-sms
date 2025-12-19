use crate::SmsClient;
use crate::SmsResult;
use crate::api::statistics::sms_packages_statistics::request::SmsPackagesStatisticsRequest;
use crate::api::statistics::sms_packages_statistics::response::SmsPackageInfo;

impl SmsClient {
    /// 套餐包信息统计
    pub async fn sms_packages_statistics(
        &self,
        request: SmsPackagesStatisticsRequest,
    ) -> SmsResult<Vec<SmsPackageInfo>> {
        self.execute(request).await
    }
}
