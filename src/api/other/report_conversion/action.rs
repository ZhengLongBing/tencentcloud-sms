use crate::SmsClient;
use crate::SmsResult;
use crate::api::other::report_conversion::request::ReportConversionRequest;
use crate::api::other::report_conversion::response::ReportConversionStatus;

impl SmsClient {
    /// 上报转化率
    pub async fn report_conversion(
        &self,
        request: ReportConversionRequest,
    ) -> SmsResult<ReportConversionStatus> {
        self.execute(request).await
    }
}
