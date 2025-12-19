use chrono::{TimeZone, Utc};
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};

type HmacSha256 = Hmac<Sha256>;

const ALGORITHM: &str = "TC3-HMAC-SHA256";
const SERVICE: &str = "sms";
const CONTENT_TYPE: &str = "application/json; charset=utf-8";

fn sha256_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hex::encode(hasher.finalize()).to_lowercase()
}

fn hmac_sha256(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut mac = HmacSha256::new_from_slice(key).expect("HMAC accepts any key size");
    mac.update(data);
    mac.finalize().into_bytes().to_vec()
}

pub struct Signer<'a> {
    secret_id: &'a str,
    secret_key: &'a str,
    host: &'a str,
    action: &'a str,
    payload: &'a str,
    timestamp: i64,
}

impl<'a> Signer<'a> {
    pub fn new(
        secret_id: &'a str,
        secret_key: &'a str,
        host: &'a str,
        action: &'a str,
        payload: &'a str,
        timestamp: i64,
    ) -> Self {
        Self {
            secret_id,
            secret_key,
            host,
            action,
            payload,
            timestamp,
        }
    }

    pub fn authorization(&self) -> String {
        let date = self.utc_date();
        let hashed_payload = sha256_hex(self.payload.as_bytes());

        // 步骤1: 构造规范请求串(CanonicalRequest)
        // 格式: HTTPRequestMethod + '\n' +
        //       CanonicalURI + '\n' +
        //       CanonicalQueryString + '\n' +
        //       CanonicalHeaders + '\n' +
        //       SignedHeaders + '\n' +
        //       HashedRequestPayload
        let canonical_headers = format!(
            "content-type:{}\nhost:{}\nx-tc-action:{}\n",
            CONTENT_TYPE,
            self.host,
            self.action.to_lowercase()
        );
        let signed_headers = "content-type;host;x-tc-action";
        let canonical_request = format!(
            "POST\n/\n\n{}\n{}\n{}",
            canonical_headers, signed_headers, hashed_payload
        );

        // 步骤2: 构造待签名字符串(StringToSign)
        // 格式: Algorithm + '\n' +
        //       RequestTimestamp + '\n' +
        //       CredentialScope + '\n' +
        //       HashedCanonicalRequest
        let credential_scope = format!("{}/{}/tc3_request", date, SERVICE);
        let hashed_canonical_request = sha256_hex(canonical_request.as_bytes());
        let string_to_sign = format!(
            "{}\n{}\n{}\n{}",
            ALGORITHM, self.timestamp, credential_scope, hashed_canonical_request
        );

        // 步骤3: 计算签名
        // SecretDate = HMAC_SHA256("TC3" + SecretKey, Date)
        // SecretService = HMAC_SHA256(SecretDate, Service)
        // SecretSigning = HMAC_SHA256(SecretService, "tc3_request")
        // Signature = HexEncode(HMAC_SHA256(SecretSigning, StringToSign))
        let secret_date = hmac_sha256(
            format!("TC3{}", self.secret_key).as_bytes(),
            date.as_bytes(),
        );
        let secret_service = hmac_sha256(&secret_date, SERVICE.as_bytes());
        let secret_signing = hmac_sha256(&secret_service, b"tc3_request");
        let signature = hex::encode(hmac_sha256(&secret_signing, string_to_sign.as_bytes()));

        // 步骤4: 构造Authorization头
        format!(
            "{} Credential={}/{}, SignedHeaders={}, Signature={}",
            ALGORITHM, self.secret_id, credential_scope, signed_headers, signature
        )
    }

    fn utc_date(&self) -> String {
        Utc.timestamp_opt(self.timestamp, 0)
            .unwrap()
            .format("%Y-%m-%d")
            .to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sha256_hex() {
        let result = sha256_hex(b"hello");
        assert_eq!(
            result,
            "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
        );
    }

    #[test]
    fn test_hmac_sha256() {
        let result = hmac_sha256(b"key", b"message");
        assert_eq!(result.len(), 32); // SHA256输出32字节
    }

    #[test]
    fn test_utc_date() {
        let signer = Signer::new(
            "test_id",
            "test_key",
            "sms.tencentcloudapi.com",
            "SendSms",
            "{}",
            1551113065, // 2019-02-25 16:17:45 UTC
        );
        assert_eq!(signer.utc_date(), "2019-02-25");
    }
}
