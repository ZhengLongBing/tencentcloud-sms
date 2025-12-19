use crate::SmsClient;
use crate::SmsResult;
use crate::api::other::describe_phone_number_info::request::DescribePhoneNumberInfoRequest;
use crate::api::other::describe_phone_number_info::response::PhoneNumberInfo;

impl SmsClient {
    /// 号码信息查询
    pub async fn describe_phone_number_info(
        &self,
        request: DescribePhoneNumberInfoRequest,
    ) -> SmsResult<Vec<PhoneNumberInfo>> {
        self.execute(request).await
    }
}
