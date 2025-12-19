use secrecy::SecretString;

#[derive(Clone)]
pub enum Credential {
    LongTerm {
        secret_id: String,
        secret_key: SecretString,
    },
    Temporary {
        secret_id: String,
        secret_key: SecretString,
        token: SecretString,
    },
}

// 自定义 Debug 实现，隐藏敏感信息
impl std::fmt::Debug for Credential {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::LongTerm { secret_id, .. } => f
                .debug_struct("Credential::LongTerm")
                .field("secret_id", &secret_id)
                .field("secret_key", &"***")
                .finish(),
            Self::Temporary { secret_id, .. } => f
                .debug_struct("Credential::Temporary")
                .field("secret_id", &secret_id)
                .field("secret_key", &"***")
                .field("token", &"***")
                .finish(),
        }
    }
}

impl Credential {
    /// 创建长期凭证
    ///
    /// # 参数
    /// - `secret_id`: SecretId
    /// - `secret_key`: SecretKey（将被 SecretString 保护）
    pub fn long_term(secret_id: impl Into<String>, secret_key: impl Into<String>) -> Self {
        Self::LongTerm {
            secret_id: secret_id.into(),
            secret_key: SecretString::new(secret_key.into().into_boxed_str()),
        }
    }

    /// 创建临时凭证
    ///
    /// # 参数
    /// - `secret_id`: SecretId
    /// - `secret_key`: SecretKey（将被 SecretString 保护）
    /// - `token`: Token（将被 SecretString 保护）
    pub fn temporary(
        secret_id: impl Into<String>,
        secret_key: impl Into<String>,
        token: impl Into<String>,
    ) -> Self {
        Self::Temporary {
            secret_id: secret_id.into(),
            secret_key: SecretString::new(secret_key.into().into_boxed_str()),
            token: SecretString::new(token.into().into_boxed_str()),
        }
    }

    /// 获取 SecretId
    pub fn secret_id(&self) -> &str {
        match self {
            Self::LongTerm { secret_id, .. } => secret_id,
            Self::Temporary { secret_id, .. } => secret_id,
        }
    }

    /// 获取 SecretKey（受保护，只在需要时暴露）
    ///
    /// # 安全性
    /// 此方法返回受保护的 SecretString，调用方需要使用 `expose_secret()` 才能访问实际值
    pub fn secret_key(&self) -> &SecretString {
        match self {
            Self::LongTerm { secret_key, .. } => secret_key,
            Self::Temporary { secret_key, .. } => secret_key,
        }
    }

    /// 获取 Token（受保护，只在需要时暴露）
    ///
    /// # 安全性
    /// 此方法返回受保护的 SecretString，调用方需要使用 `expose_secret()` 才能访问实际值
    pub fn token(&self) -> Option<&SecretString> {
        match self {
            Self::LongTerm { .. } => None,
            Self::Temporary { token, .. } => Some(token),
        }
    }
}
