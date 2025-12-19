use crate::SmsClient;
use crate::SmsResult;
use crate::api::send_sms::request::SendSmsRequest;
use crate::api::send_sms::response::SendStatus;

impl SmsClient {
    /// 发送短信
    ///
    /// # 参数
    /// - `request`: 发送短信请求
    ///
    /// # 返回
    /// 成功时返回每个号码的发送状态列表
    ///
    /// # 错误
    /// - `InvalidParameter`: 参数错误（手机号格式、模板ID等）
    /// - `RateLimited`: 触发频率限制
    /// - `InsufficientBalance`: 余额不足
    /// - `PartialFailure`: 部分号码发送失败
    pub async fn send_sms(&self, request: SendSmsRequest) -> SmsResult<Vec<SendStatus>> {
        self.execute(request).await
    }

    /// 快捷发送短信(无模板参数)
    ///
    /// 这是一个便捷方法,适用于不需要模板参数的简单短信发送场景。
    ///
    /// # 参数
    /// - `app_id`: SMS 应用 ID (如 "1400123456")
    /// - `phone_numbers`: 手机号列表,支持国内和国际号码
    /// - `template_id`: 短信模板 ID
    /// - `sign_name`: 短信签名名称
    ///
    /// # 示例
    /// ```no_run
    /// # use tencentcloud_sms::{SmsClient, Credential, ClientConfig};
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// # let client = SmsClient::new(
    /// #     Credential::long_term("secret_id", "secret_key"),
    /// #     ClientConfig::default()
    /// # )?;
    /// let results = client.send_simple_sms(
    ///     "1400123456",
    ///     &["13800000000", "13900000000"],
    ///     "123456",
    ///     "公司名称",
    /// ).await?;
    ///
    /// for status in results {
    ///     if status.is_success() {
    ///         println!("✓ {} 发送成功", status.phone_number);
    ///     }
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn send_simple_sms(
        &self,
        app_id: impl Into<String>,
        phone_numbers: &[impl AsRef<str>],
        template_id: impl Into<String>,
        sign_name: impl Into<String>,
    ) -> SmsResult<Vec<SendStatus>> {
        let request = SendSmsRequest::builder()
            .phone_number_set(
                phone_numbers
                    .iter()
                    .map(|s| s.as_ref().to_string())
                    .collect(),
            )
            .sms_sdk_app_id(app_id)
            .template_id(template_id)
            .sign_name(sign_name)
            .build();

        self.send_sms(request).await
    }

    /// 快捷发送带模板参数的短信
    ///
    /// 这是一个便捷方法,适用于需要填充模板参数的短信发送场景。
    ///
    /// # 参数
    /// - `app_id`: SMS 应用 ID (如 "1400123456")
    /// - `phone_numbers`: 手机号列表
    /// - `template_id`: 短信模板 ID
    /// - `sign_name`: 短信签名名称
    /// - `template_params`: 模板参数列表,按模板中的占位符顺序填充
    ///
    /// # 示例
    /// ```no_run
    /// # use tencentcloud_sms::{SmsClient, Credential, ClientConfig};
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// # let client = SmsClient::new(
    /// #     Credential::long_term("secret_id", "secret_key"),
    /// #     ClientConfig::default()
    /// # )?;
    /// // 假设模板内容为: "您的验证码是{1},请在{2}分钟内完成验证"
    /// let results = client.send_template_sms(
    ///     "1400123456",
    ///     &["13800000000"],
    ///     "123456",
    ///     "公司名称",
    ///     &["888888", "5"],  // 验证码和有效期
    /// ).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn send_template_sms(
        &self,
        app_id: impl Into<String>,
        phone_numbers: &[impl AsRef<str>],
        template_id: impl Into<String>,
        sign_name: impl Into<String>,
        template_params: &[impl AsRef<str>],
    ) -> SmsResult<Vec<SendStatus>> {
        let request = SendSmsRequest::builder()
            .phone_number_set(
                phone_numbers
                    .iter()
                    .map(|s| s.as_ref().to_string())
                    .collect(),
            )
            .sms_sdk_app_id(app_id)
            .template_id(template_id)
            .sign_name(sign_name)
            .template_param_set(
                template_params
                    .iter()
                    .map(|s| s.as_ref().to_string())
                    .collect(),
            )
            .build();

        self.send_sms(request).await
    }

    /// 发送单条短信(最简化版本)
    ///
    /// 这是最简化的快捷方法,用于向单个手机号发送不含模板参数的短信。
    ///
    /// # 参数
    /// - `app_id`: SMS 应用 ID
    /// - `phone_number`: 单个手机号
    /// - `template_id`: 短信模板 ID
    /// - `sign_name`: 短信签名名称
    ///
    /// # 返回
    /// 返回该手机号的发送状态
    ///
    /// # 示例
    /// ```no_run
    /// # use tencentcloud_sms::{SmsClient, Credential, ClientConfig};
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// # let client = SmsClient::new(
    /// #     Credential::long_term("secret_id", "secret_key"),
    /// #     ClientConfig::default()
    /// # )?;
    /// let status = client.send_single_sms(
    ///     "1400123456",
    ///     "13800000000",
    ///     "123456",
    ///     "公司名称",
    /// ).await?;
    ///
    /// if status.is_success() {
    ///     println!("短信发送成功!");
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn send_single_sms(
        &self,
        app_id: impl Into<String>,
        phone_number: impl AsRef<str>,
        template_id: impl Into<String>,
        sign_name: impl Into<String>,
    ) -> SmsResult<SendStatus> {
        let results = self
            .send_simple_sms(app_id, &[phone_number], template_id, sign_name)
            .await?;

        // 单条发送应该返回一个结果
        results.into_iter().next().ok_or_else(|| {
            crate::SmsError::UnexpectedResponse("发送单条短信时 API 返回空结果".to_string())
        })
    }

    /// 发送单条带模板参数的短信
    ///
    /// # 参数
    /// - `app_id`: SMS 应用 ID
    /// - `phone_number`: 单个手机号
    /// - `template_id`: 短信模板 ID
    /// - `sign_name`: 短信签名名称
    /// - `template_params`: 模板参数列表
    ///
    /// # 返回
    /// 返回该手机号的发送状态
    ///
    /// # 示例
    /// ```no_run
    /// # use tencentcloud_sms::{SmsClient, Credential, ClientConfig};
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// # let client = SmsClient::new(
    /// #     Credential::long_term("secret_id", "secret_key"),
    /// #     ClientConfig::default()
    /// # )?;
    /// let status = client.send_single_template_sms(
    ///     "1400123456",
    ///     "13800000000",
    ///     "123456",
    ///     "公司名称",
    ///     &["888888", "5"],
    /// ).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn send_single_template_sms(
        &self,
        app_id: impl Into<String>,
        phone_number: impl AsRef<str>,
        template_id: impl Into<String>,
        sign_name: impl Into<String>,
        template_params: &[impl AsRef<str>],
    ) -> SmsResult<SendStatus> {
        let results = self
            .send_template_sms(
                app_id,
                &[phone_number],
                template_id,
                sign_name,
                template_params,
            )
            .await?;

        // 单条发送应该返回一个结果
        results.into_iter().next().ok_or_else(|| {
            crate::SmsError::UnexpectedResponse(
                "发送单条短信（带模板参数）时 API 返回空结果".to_string(),
            )
        })
    }
}
