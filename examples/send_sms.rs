use tencentcloud_sms::{ClientConfig, Credential, SendSmsRequest, SmsClient};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 从环境变量读取配置
    let secret_id = std::env::var("TENCENT_SECRET_ID")?;
    let secret_key = std::env::var("TENCENT_SECRET_KEY")?;
    let app_id = std::env::var("TENCENT_SMS_APP_ID")?;
    let sign_name = std::env::var("TENCENT_SMS_SIGN_NAME")?;
    let template_id = std::env::var("TENCENT_SMS_TEMPLATE_ID")?;
    let phone_number = std::env::var("TENCENT_TEST_PHONE")?;

    // 创建客户端
    let client = SmsClient::new(
        Credential::long_term(secret_id, secret_key),
        ClientConfig::default(),
    )?;

    // 构建发送请求
    let request = SendSmsRequest::builder()
        .phone_number_set(vec![phone_number])
        .sms_sdk_app_id(app_id)
        .template_id(template_id)
        .sign_name(sign_name)
        .template_param_set(vec!["123456".to_string(), "5".to_string()])
        .build();

    // 发送短信
    let result = client.send_sms(request).await?;

    // 输出结果
    for status in result {
        println!("号码: {}", status.phone_number);
        println!("状态: {}", status.code);
        println!("消息: {}", status.message);
        println!("费用: {}", status.fee);
    }

    Ok(())
}
