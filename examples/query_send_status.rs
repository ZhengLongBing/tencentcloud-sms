use tencentcloud_sms::{ClientConfig, Credential, PullSmsSendStatusRequest, SmsClient};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let secret_id = std::env::var("TENCENT_SECRET_ID")?;
    let secret_key = std::env::var("TENCENT_SECRET_KEY")?;
    let app_id = std::env::var("TENCENT_SMS_APP_ID")?;

    let client = SmsClient::new(
        Credential::long_term(secret_id, secret_key),
        ClientConfig::default(),
    )?;

    // 查询发送状态
    let request = PullSmsSendStatusRequest::builder()
        .sms_sdk_app_id(app_id)
        .limit(10)
        .build();

    let statuses = client.pull_sms_send_status(request).await?;

    println!("共查询到 {} 条发送状态", statuses.len());
    for status in statuses {
        println!("  SerialNo: {}", status.serial_no);
        println!("  号码: {}", status.phone_number);
        println!("  状态: {}", status.report_status);
        println!("  描述: {}", status.description);
        println!("---");
    }

    Ok(())
}
