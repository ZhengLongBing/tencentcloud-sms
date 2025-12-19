use std::time::Duration;

/// 腾讯云服务地域
///
/// 该枚举定义了腾讯云支持的所有地域，用于指定 `X-TC-Region` 请求头。
/// 与官方 SDK 保持一致。
///
/// # 国内地域
/// - `ApGuangzhou` - 广州（默认）
/// - `ApBeijing` - 北京
/// - `ApNanjing` - 南京
/// - `ApShanghai` - 上海
/// - `ApChengdu` - 成都
/// - `ApChongqing` - 重庆
/// - `ApHongkong` - 香港
///
/// # 金融地域
/// 金融地域与普通地域隔离，使用 `Endpoint::Region` 时会自动使用金融区域名。
/// - `ApShanghaiFsi` - 上海金融
/// - `ApShenzhenFsi` - 深圳金融
///
/// # 国际地域
/// - `ApSingapore` - 新加坡
/// - `ApBangkok` - 曼谷
/// - `ApTokyo` - 东京
/// - `ApSeoul` - 首尔
/// - `ApMumbai` - 孟买
/// - `EuFrankfurt` - 法兰克福
/// - `EuMoscow` - 莫斯科
/// - `NaSiliconvalley` - 硅谷
/// - `NaAshburn` - 弗吉尼亚
/// - `NaToronto` - 多伦多
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Region {
    // ========== 国内地域 ==========
    /// 广州（默认）
    #[default]
    ApGuangzhou,
    /// 北京
    ApBeijing,
    /// 南京
    ApNanjing,
    /// 上海
    ApShanghai,
    /// 成都
    ApChengdu,
    /// 重庆
    ApChongqing,
    /// 香港
    ApHongkong,

    // ========== 金融地域 ==========
    /// 上海金融
    ApShanghaiFsi,
    /// 深圳金融
    ApShenzhenFsi,

    // ========== 国际地域 ==========
    /// 新加坡
    ApSingapore,
    /// 曼谷
    ApBangkok,
    /// 东京
    ApTokyo,
    /// 首尔
    ApSeoul,
    /// 孟买
    ApMumbai,
    /// 法兰克福
    EuFrankfurt,
    /// 莫斯科
    EuMoscow,
    /// 硅谷
    NaSiliconvalley,
    /// 弗吉尼亚
    NaAshburn,
    /// 多伦多
    NaToronto,
}

impl Region {
    /// 返回地域代码字符串，用于 X-TC-Region 请求头
    pub fn as_str(&self) -> &'static str {
        match self {
            // 国内
            Self::ApGuangzhou => "ap-guangzhou",
            Self::ApBeijing => "ap-beijing",
            Self::ApNanjing => "ap-nanjing",
            Self::ApShanghai => "ap-shanghai",
            Self::ApChengdu => "ap-chengdu",
            Self::ApChongqing => "ap-chongqing",
            Self::ApHongkong => "ap-hongkong",
            // 金融
            Self::ApShanghaiFsi => "ap-shanghai-fsi",
            Self::ApShenzhenFsi => "ap-shenzhen-fsi",
            // 国际
            Self::ApSingapore => "ap-singapore",
            Self::ApBangkok => "ap-bangkok",
            Self::ApTokyo => "ap-tokyo",
            Self::ApSeoul => "ap-seoul",
            Self::ApMumbai => "ap-mumbai",
            Self::EuFrankfurt => "eu-frankfurt",
            Self::EuMoscow => "eu-moscow",
            Self::NaSiliconvalley => "na-siliconvalley",
            Self::NaAshburn => "na-ashburn",
            Self::NaToronto => "na-toronto",
        }
    }

    /// 判断是否为金融地域
    pub fn is_financial(&self) -> bool {
        matches!(self, Self::ApShanghaiFsi | Self::ApShenzhenFsi)
    }

    /// 返回地域对应的 SMS API 域名
    pub fn host(&self) -> &'static str {
        match self {
            // 国内
            Self::ApGuangzhou => "sms.ap-guangzhou.tencentcloudapi.com",
            Self::ApBeijing => "sms.ap-beijing.tencentcloudapi.com",
            Self::ApNanjing => "sms.ap-nanjing.tencentcloudapi.com",
            Self::ApShanghai => "sms.ap-shanghai.tencentcloudapi.com",
            Self::ApChengdu => "sms.ap-chengdu.tencentcloudapi.com",
            Self::ApChongqing => "sms.ap-chongqing.tencentcloudapi.com",
            Self::ApHongkong => "sms.ap-hongkong.tencentcloudapi.com",
            // 金融
            Self::ApShanghaiFsi => "sms.ap-shanghai-fsi.tencentcloudapi.com",
            Self::ApShenzhenFsi => "sms.ap-shenzhen-fsi.tencentcloudapi.com",
            // 国际
            Self::ApSingapore => "sms.ap-singapore.tencentcloudapi.com",
            Self::ApBangkok => "sms.ap-bangkok.tencentcloudapi.com",
            Self::ApTokyo => "sms.ap-tokyo.tencentcloudapi.com",
            Self::ApSeoul => "sms.ap-seoul.tencentcloudapi.com",
            Self::ApMumbai => "sms.ap-mumbai.tencentcloudapi.com",
            Self::EuFrankfurt => "sms.eu-frankfurt.tencentcloudapi.com",
            Self::EuMoscow => "sms.eu-moscow.tencentcloudapi.com",
            Self::NaSiliconvalley => "sms.na-siliconvalley.tencentcloudapi.com",
            Self::NaAshburn => "sms.na-ashburn.tencentcloudapi.com",
            Self::NaToronto => "sms.na-toronto.tencentcloudapi.com",
        }
    }
}

/// API 接入点配置
///
/// 定义 HTTP 请求发送到的域名。
///
/// # 接入点与地域的区别
/// - **接入点 (Endpoint)**: 网络入口，决定 HTTP 请求发送到哪个服务器
/// - **地域 (Region)**: 服务地域，通过 `X-TC-Region` 头指定，决定数据处理位置
///
/// # 各选项说明
/// - `Nearest`: 就近接入，使用 `sms.tencentcloudapi.com`，系统自动路由到最近服务器
/// - `Region`: 使用 `ClientConfig::region` 对应的地域接入点
/// - `International`: 国际短信接入点 `sms.intl.tencentcloudapi.com`
/// - `Custom`: 自定义域名
///
/// # 金融地域注意
/// 金融地域必须使用 `Region` 接入点。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Endpoint {
    /// 就近接入点 `sms.tencentcloudapi.com`（默认）
    #[default]
    Nearest,
    /// 使用 `ClientConfig::region` 对应的地域接入点
    Region,
    /// 国际短信接入点 `sms.intl.tencentcloudapi.com`
    International,
    /// 自定义域名（高级用法）
    Custom(String),
}

impl Endpoint {
    /// 根据地域获取接入点域名
    pub fn host<'a>(&'a self, region: &Region) -> &'a str {
        match self {
            Self::Nearest => "sms.tencentcloudapi.com",
            // Region::host() 返回 &'static str，满足 'a 的要求
            Self::Region => region.host(),
            Self::International => "sms.intl.tencentcloudapi.com",
            Self::Custom(host) => host.as_str(),
        }
    }
}

#[derive(Debug, Clone, typed_builder::TypedBuilder)]
pub struct RetryConfig {
    #[builder(default = 3)]
    pub max_retries: u64,
    #[builder(default = Duration::from_millis(100))]
    pub initial_backoff: Duration,
    #[builder(default = Duration::from_secs(10))]
    pub max_backoff: Duration,
    #[builder(default = 2.0)]
    pub backoff_multiplier: f64,
    #[builder(default = true)]
    pub add_jitter: bool,
}

impl Default for RetryConfig {
    fn default() -> Self {
        Self::builder().build()
    }
}

impl RetryConfig {
    /// 创建一个新的默认重试配置
    pub fn new() -> Self {
        Self::default()
    }
}

/// 客户端配置
///
/// # 示例
///
/// ```
/// use tencentcloud_sms::{ClientConfig, Region, Endpoint};
///
/// // 默认配置（广州地域，就近接入）
/// let config = ClientConfig::default();
///
/// // 指定地域
/// let config = ClientConfig::builder()
///     .region(Region::ApBeijing)
///     .build();
///
/// // 金融地域（需使用 Region 接入点）
/// let config = ClientConfig::builder()
///     .region(Region::ApShanghaiFsi)
///     .endpoint(Endpoint::Region)
///     .build();
///
/// // 国际短信
/// let config = ClientConfig::builder()
///     .endpoint(Endpoint::International)
///     .build();
/// ```
#[derive(Debug, Clone, typed_builder::TypedBuilder)]
pub struct ClientConfig {
    /// 服务地域
    ///
    /// 指定 API 的服务地域，用于 `X-TC-Region` 请求头。
    /// 默认为广州 (`ApGuangzhou`)。
    #[builder(default)]
    pub region: Region,

    /// 接入点配置
    ///
    /// - `Nearest`: 就近接入（默认）
    /// - `Region(region)`: 指定地域接入点
    /// - `International`: 国际短信接入点
    /// - `Custom(host)`: 自定义域名
    #[builder(default)]
    pub endpoint: Endpoint,

    /// 请求超时时间
    #[builder(default = Duration::from_secs(30))]
    pub timeout: Duration,

    /// 重试配置
    #[builder(default = Some(RetryConfig::default()))]
    pub retry: Option<RetryConfig>,

    /// 代理服务器地址
    #[builder(default)]
    pub proxy: Option<String>,

    /// 是否使用 HTTPS
    #[builder(default = true)]
    pub is_https: bool,
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self::builder().build()
    }
}

impl ClientConfig {
    /// 创建默认配置
    pub fn new() -> Self {
        Self::default()
    }

    /// 验证配置是否合法
    ///
    /// # 错误
    /// - 超时时间为 0
    /// - 金融地域未使用 Region 接入点
    /// - 重试配置参数无效
    pub fn validate(&self) -> crate::SmsResult<()> {
        // 验证超时时间
        if self.timeout.as_secs() == 0 && self.timeout.subsec_nanos() == 0 {
            return Err(crate::SmsError::Configuration(
                "超时时间不能为 0".to_string(),
            ));
        }

        // 验证金融地域必须使用 Region 接入点
        if self.region.is_financial() && !matches!(self.endpoint, Endpoint::Region) {
            return Err(crate::SmsError::Configuration(format!(
                "金融地域 {:?} 必须使用 Endpoint::Region 接入点，当前使用的是 {:?}",
                self.region, self.endpoint
            )));
        }

        // 验证重试配置
        if let Some(retry) = &self.retry {
            if retry.max_retries == 0 {
                return Err(crate::SmsError::Configuration(
                    "最大重试次数至少为 1".to_string(),
                ));
            }

            if retry.initial_backoff.as_secs() == 0 && retry.initial_backoff.subsec_nanos() == 0 {
                return Err(crate::SmsError::Configuration(
                    "初始退避时间不能为 0".to_string(),
                ));
            }

            if retry.max_backoff < retry.initial_backoff {
                return Err(crate::SmsError::Configuration(
                    "最大退避时间不能小于初始退避时间".to_string(),
                ));
            }

            if retry.backoff_multiplier < 1.0 {
                return Err(crate::SmsError::Configuration(
                    "退避倍数必须 >= 1.0".to_string(),
                ));
            }
        }

        Ok(())
    }

    /// 使用指定地域创建配置
    ///
    /// # 示例
    /// ```
    /// use tencentcloud_sms::{ClientConfig, Region};
    ///
    /// let config = ClientConfig::with_region(Region::ApBeijing);
    /// ```
    pub fn with_region(region: Region) -> Self {
        Self::builder().region(region).build()
    }

    /// 使用上海金融地域创建配置
    ///
    /// 自动设置 Region 为上海金融区，Endpoint 为 Region 接入点。
    ///
    /// # 示例
    /// ```
    /// use tencentcloud_sms::ClientConfig;
    ///
    /// let config = ClientConfig::financial_shanghai();
    /// ```
    pub fn financial_shanghai() -> Self {
        Self::builder()
            .region(Region::ApShanghaiFsi)
            .endpoint(Endpoint::Region)
            .build()
    }

    /// 使用深圳金融地域创建配置
    ///
    /// 自动设置 Region 为深圳金融区，Endpoint 为 Region 接入点。
    ///
    /// # 示例
    /// ```
    /// use tencentcloud_sms::ClientConfig;
    ///
    /// let config = ClientConfig::financial_shenzhen();
    /// ```
    pub fn financial_shenzhen() -> Self {
        Self::builder()
            .region(Region::ApShenzhenFsi)
            .endpoint(Endpoint::Region)
            .build()
    }

    /// 使用国际短信接入点创建配置
    ///
    /// # 示例
    /// ```
    /// use tencentcloud_sms::ClientConfig;
    ///
    /// let config = ClientConfig::international();
    /// ```
    pub fn international() -> Self {
        Self::builder().endpoint(Endpoint::International).build()
    }

    /// 自定义超时时间
    ///
    /// # 示例
    /// ```
    /// use std::time::Duration;
    /// use tencentcloud_sms::ClientConfig;
    ///
    /// let config = ClientConfig::with_timeout(Duration::from_secs(60));
    /// ```
    pub fn with_timeout(timeout: Duration) -> Self {
        Self::builder().timeout(timeout).build()
    }

    /// 禁用重试
    ///
    /// # 示例
    /// ```
    /// use tencentcloud_sms::ClientConfig;
    ///
    /// let config = ClientConfig::without_retry();
    /// ```
    pub fn without_retry() -> Self {
        Self::builder().retry(None).build()
    }

    /// 自定义重试配置
    ///
    /// # 示例
    /// ```
    /// use tencentcloud_sms::{ClientConfig, RetryConfig};
    ///
    /// let retry_config = RetryConfig::builder()
    ///     .max_retries(5)
    ///     .build();
    /// let config = ClientConfig::with_retry(retry_config);
    /// ```
    pub fn with_retry(retry: RetryConfig) -> Self {
        Self::builder().retry(Some(retry)).build()
    }

    /// 获取实际使用的域名
    pub fn host(&self) -> &str {
        self.endpoint.host(&self.region)
    }
}
