/// 端到端测试（E2E Tests）
use crate::common;
use tencentcloud_sms::{ClientConfig, Credential, SendSmsRequest, SmsClient};

/// E2E 真实 API 测试（需要真实凭证）
///
/// 使用方法：
/// 1. 复制 .env.example 为 .env 并填入真实配置
/// 2. 运行测试：
/// ```bash
/// cargo test test_real_send_sms -- --ignored --nocapture
/// ```
///
/// 或者直接设置环境变量：
/// ```bash
/// export TENCENT_SECRET_ID="your_secret_id"
/// export TENCENT_SECRET_KEY="your_secret_key"
/// export TENCENT_SMS_APP_ID="your_app_id"
/// export TENCENT_SMS_TEMPLATE_ID="your_template_id"
/// export TENCENT_SMS_SIGN_NAME="your_sign_name"
/// export TENCENT_TEST_PHONE="your_test_phone"
/// export TENCENT_SMS_TEMPLATE_PARAMS="123456,5"  # 逗号分隔的模板参数
///
/// cargo test test_real_send_sms -- --ignored --nocapture
/// ```
#[tokio::test]
#[ignore]
async fn test_real_send_sms() {
    common::init_test_logging();

    // 从 .env 文件加载环境变量（如果存在）
    let _ = dotenvy::dotenv();

    // 从环境变量读取真实凭证
    let secret_id = std::env::var("TENCENT_SECRET_ID").expect("请设置 TENCENT_SECRET_ID 环境变量");
    let secret_key =
        std::env::var("TENCENT_SECRET_KEY").expect("请设置 TENCENT_SECRET_KEY 环境变量");
    let app_id = std::env::var("TENCENT_SMS_APP_ID").expect("请设置 TENCENT_SMS_APP_ID 环境变量");
    let template_id =
        std::env::var("TENCENT_SMS_TEMPLATE_ID").expect("请设置 TENCENT_SMS_TEMPLATE_ID 环境变量");
    let sign_name =
        std::env::var("TENCENT_SMS_SIGN_NAME").expect("请设置 TENCENT_SMS_SIGN_NAME 环境变量");
    let test_phone =
        std::env::var("TENCENT_TEST_PHONE").expect("请设置 TENCENT_TEST_PHONE 环境变量");

    // 模板参数（可选，逗号分隔）
    let template_params: Option<Vec<String>> = std::env::var("TENCENT_SMS_TEMPLATE_PARAMS")
        .ok()
        .filter(|s| !s.is_empty())
        .map(|s| s.split(',').map(|p| p.trim().to_string()).collect());

    // 创建真实的客户端
    let client = SmsClient::new(
        Credential::long_term(secret_id, secret_key),
        ClientConfig::default(),
    )
    .expect("创建客户端失败");

    // 发送真实短信
    let request = match template_params {
        Some(params) => SendSmsRequest::builder()
            .phone_number_set(vec![test_phone])
            .sms_sdk_app_id(app_id)
            .template_id(template_id)
            .sign_name(sign_name)
            .template_param_set(params)
            .build(),
        None => SendSmsRequest::builder()
            .phone_number_set(vec![test_phone])
            .sms_sdk_app_id(app_id)
            .template_id(template_id)
            .sign_name(sign_name)
            .build(),
    };

    let result = client.send_sms(request).await;

    // 验证结果
    match result {
        Ok(statuses) => {
            println!("发送成功！");
            for status in statuses {
                println!("  号码: {}", status.phone_number);
                println!("  状态码: {}", status.code);
                println!("  消息: {}", status.message);
                println!("  费用: {}", status.fee);
            }
        }
        Err(e) => {
            // 检查是否是限流错误
            let error_msg = format!("{}", e);
            if error_msg.contains("LimitExceeded") {
                println!("⚠️  发送失败: 已达到每日发送限额");
                println!("   这是预期的限流保护，不是测试失败");
                println!("   错误详情: {}", e);
                // 限流错误不视为测试失败
                return;
            }

            println!("发送失败: {}", e);
            panic!("真实 API 调用失败: {:?}", e);
        }
    }
}
