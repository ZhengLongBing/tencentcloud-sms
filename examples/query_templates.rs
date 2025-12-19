use tencentcloud_sms::{ClientConfig, Credential, DescribeSmsTemplateListRequest, SmsClient};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let secret_id = std::env::var("TENCENT_SECRET_ID")?;
    let secret_key = std::env::var("TENCENT_SECRET_KEY")?;

    // 从环境变量读取模板ID（可选）
    let template_id = std::env::var("TENCENT_SMS_TEMPLATE_ID")
        .ok()
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0);

    let client = SmsClient::new(
        Credential::long_term(secret_id, secret_key),
        ClientConfig::default(),
    )?;

    // 查询指定模板
    let request = DescribeSmsTemplateListRequest::builder()
        .template_id_set(vec![template_id])
        .international(0)
        .build();

    let templates = client.describe_sms_template_list(request).await?;

    println!("共查询到 {} 个模板", templates.len());
    for tpl in templates {
        println!("  模板ID: {}", tpl.template_id);
        println!("  模板名称: {}", tpl.template_name);
        println!("  状态码: {}", tpl.status_code);
        println!("  审核回复: {}", tpl.review_reply);
        println!("  创建时间: {}", tpl.create_time);
        println!("---");
    }

    Ok(())
}
