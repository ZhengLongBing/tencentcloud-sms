use chrono::{Duration, Local};
use tencentcloud_sms::{ClientConfig, Credential, SendStatusStatisticsRequest, SmsClient};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let secret_id = std::env::var("TENCENT_SECRET_ID")?;
    let secret_key = std::env::var("TENCENT_SECRET_KEY")?;
    let app_id = std::env::var("TENCENT_SMS_APP_ID")?;

    let client = SmsClient::new(
        Credential::long_term(secret_id, secret_key),
        ClientConfig::default(),
    )?;

    // 查询最近7天的发送统计
    let now = Local::now();
    let seven_days_ago = now - Duration::days(7);
    let begin_time = seven_days_ago.format("%Y%m%d%H").to_string();
    let end_time = now.format("%Y%m%d%H").to_string();

    let request = SendStatusStatisticsRequest::builder()
        .begin_time(begin_time)
        .end_time(end_time)
        .sms_sdk_app_id(app_id)
        .limit(10)
        .build();

    let stats = client.send_status_statistics(request).await?;

    println!("发送统计:");
    println!("  总计费条数: {}", stats.fee_count);
    println!("  总请求次数: {}", stats.request_count);
    println!("  成功请求次数: {}", stats.request_success_count);

    Ok(())
}
