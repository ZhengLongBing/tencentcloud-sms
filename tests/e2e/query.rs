/// 查询类 API E2E 测试
///
/// 测试签名列表、模板列表等查询接口
use crate::common;
use tencentcloud_sms::{
    ClientConfig, Credential, DescribeSmsSignListRequest, DescribeSmsTemplateListRequest,
    SendStatusStatisticsRequest, SmsClient,
};

/// 创建测试客户端
fn create_client() -> SmsClient {
    let _ = dotenvy::dotenv();

    let secret_id = std::env::var("TENCENT_SECRET_ID").expect("请设置 TENCENT_SECRET_ID 环境变量");
    let secret_key =
        std::env::var("TENCENT_SECRET_KEY").expect("请设置 TENCENT_SECRET_KEY 环境变量");

    SmsClient::new(
        Credential::long_term(secret_id, secret_key),
        ClientConfig::default(),
    )
    .expect("创建客户端失败")
}

/// 获取签名 ID
fn get_sign_id() -> u64 {
    std::env::var("TENCENT_SMS_SIGN_ID")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0)
}

/// 获取模板 ID
fn get_template_id() -> u64 {
    std::env::var("TENCENT_SMS_TEMPLATE_ID")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0)
}

/// 获取应用 ID
fn get_app_id() -> String {
    std::env::var("TENCENT_SMS_APP_ID").expect("请设置 TENCENT_SMS_APP_ID 环境变量")
}

/// 查询签名列表
#[tokio::test]
#[ignore]
async fn test_describe_sms_sign_list() {
    common::init_test_logging();
    let client = create_client();
    let sign_id = get_sign_id();

    let request = DescribeSmsSignListRequest::builder()
        .sign_id_set(vec![sign_id])
        .international(0)
        .build();

    let result = client.describe_sms_sign_list(request).await;

    match result {
        Ok(signs) => {
            println!("查询签名列表成功，共 {} 个签名", signs.len());
            for sign in &signs {
                println!(
                    "  签名ID: {}, 名称: {}, 状态: {}",
                    sign.sign_id, sign.sign_name, sign.status_code
                );
            }
        }
        Err(e) => {
            println!("查询签名列表失败: {}", e);
            panic!("API 调用失败: {:?}", e);
        }
    }
}

/// 查询模板列表
#[tokio::test]
#[ignore]
async fn test_describe_sms_template_list() {
    common::init_test_logging();
    let client = create_client();
    let template_id = get_template_id();

    let request = DescribeSmsTemplateListRequest::builder()
        .template_id_set(vec![template_id])
        .international(0)
        .build();

    let result = client.describe_sms_template_list(request).await;

    match result {
        Ok(templates) => {
            println!("查询模板列表成功，共 {} 个模板", templates.len());
            for tpl in &templates {
                println!(
                    "  模板ID: {}, 名称: {}, 状态: {}",
                    tpl.template_id, tpl.template_name, tpl.status_code
                );
            }
        }
        Err(e) => {
            println!("查询模板列表失败: {}", e);
            panic!("API 调用失败: {:?}", e);
        }
    }
}

/// 查询发送统计
#[tokio::test]
#[ignore]
async fn test_send_status_statistics() {
    common::init_test_logging();
    let client = create_client();
    let app_id = get_app_id();

    // 构建时间参数（格式：yyyymmddhh）
    // 查询最近7天的数据
    use chrono::{Duration, Local};
    let now = Local::now();
    let seven_days_ago = now - Duration::days(7);

    // 格式化为 yyyymmddhh 字符串
    let end_time = now.format("%Y%m%d%H").to_string();
    let begin_time = seven_days_ago.format("%Y%m%d%H").to_string();

    let request = SendStatusStatisticsRequest::builder()
        .begin_time(begin_time)
        .end_time(end_time)
        .sms_sdk_app_id(app_id)
        .limit(10)
        .build();

    let result = client.send_status_statistics(request).await;

    match result {
        Ok(statistics) => {
            println!("查询发送统计成功");
            println!("  总计费条数: {}", statistics.fee_count);
            println!("  总请求次数: {}", statistics.request_count);
            println!("  成功请求次数: {}", statistics.request_success_count);
        }
        Err(e) => {
            println!("查询发送统计失败: {}", e);
            panic!("API 调用失败: {:?}", e);
        }
    }
}
