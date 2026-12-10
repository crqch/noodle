use std::{
    fmt,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use base64::{
    Engine,
    engine::general_purpose::{STANDARD, STANDARD_NO_PAD, URL_SAFE, URL_SAFE_NO_PAD},
};
use reqwest::Client;
use serde::{Deserialize, de::DeserializeOwned};
use url::Url;

const MOBILE_SERVICE: &str = "moodle_mobile_app";
const USER_AGENT: &str = concat!("noodle/", env!("CARGO_PKG_VERSION"));

#[derive(Debug)]
pub enum MoodleError {
    InvalidUrl(String),
    InvalidToken(String),
    Http(reqwest::Error),
    Api { errorcode: String, message: String },
    Decode(String),
}

impl fmt::Display for MoodleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidUrl(msg) => write!(f, "invalid Moodle URL: {msg}"),
            Self::InvalidToken(msg) => write!(f, "invalid token: {msg}"),
            Self::Http(err) => write!(f, "network error: {err}"),
            Self::Api { errorcode, message } => {
                if errorcode.is_empty() {
                    write!(f, "Moodle API error: {message}")
                } else {
                    write!(f, "Moodle API error ({errorcode}): {message}")
                }
            }
            Self::Decode(msg) => write!(f, "unexpected Moodle response: {msg}"),
        }
    }
}

impl std::error::Error for MoodleError {}

impl From<reqwest::Error> for MoodleError {
    fn from(value: reqwest::Error) -> Self {
        Self::Http(value)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedToken {
    pub wstoken: String,
    pub privatetoken: Option<String>,
    pub signature: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct SiteInfo {
    pub sitename: String,
    pub username: String,
    pub fullname: String,
    pub userid: u64,
    #[serde(default)]
    pub siteurl: String,
    #[serde(default)]
    pub release: Option<String>,
}

#[derive(Debug, Deserialize)]
struct TokenEndpointResponse {
    token: Option<String>,
    privatetoken: Option<String>,
    error: Option<String>,
    errorcode: Option<String>,
}

pub struct MoodleClient {
    base_url: String,
    wstoken: String,
    http: Client,
}

impl MoodleClient {
    pub fn new(
        base_url: impl Into<String>,
        wstoken: impl Into<String>,
    ) -> Result<Self, MoodleError> {
        let base_url = normalize_base_url(&base_url.into())?;
        let http = build_http_client()?;
        Ok(Self {
            base_url,
            wstoken: wstoken.into(),
            http,
        })
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    pub async fn call<T: DeserializeOwned>(
        &self,
        wsfunction: &str,
        params: &[(&str, &str)],
    ) -> Result<T, MoodleError> {
        let endpoint = format!("{}/webservice/rest/server.php", self.base_url);
        let mut form: Vec<(&str, &str)> = Vec::with_capacity(params.len() + 3);
        form.push(("wstoken", &self.wstoken));
        form.push(("wsfunction", wsfunction));
        form.push(("moodlewsrestformat", "json"));
        form.extend_from_slice(params);

        let response = self
            .http
            .post(&endpoint)
            .form(&form)
            .send()
            .await?
            .error_for_status()?;

        let value: serde_json::Value = response
            .json()
            .await
            .map_err(|err| MoodleError::Decode(err.to_string()))?;

        check_api_error(&value)?;

        serde_json::from_value(value).map_err(|err| MoodleError::Decode(err.to_string()))
    }

    pub async fn get_site_info(&self) -> Result<SiteInfo, MoodleError> {
        self.call("core_webservice_get_site_info", &[]).await
    }
}

pub async fn login_with_password(
    base_url: &str,
    username: &str,
    password: &str,
) -> Result<ParsedToken, MoodleError> {
    let base_url = normalize_base_url(base_url)?;
    let http = build_http_client()?;
    let endpoint = format!("{base_url}/login/token.php");

    let response = http
        .post(&endpoint)
        .form(&[
            ("username", username),
            ("password", password),
            ("service", MOBILE_SERVICE),
        ])
        .send()
        .await?
        .error_for_status()?;

    let payload: TokenEndpointResponse = response
        .json()
        .await
        .map_err(|err| MoodleError::Decode(err.to_string()))?;

    if let Some(error) = payload.error {
        return Err(MoodleError::Api {
            errorcode: payload.errorcode.unwrap_or_default(),
            message: error,
        });
    }

    let wstoken = payload
        .token
        .filter(|token| !token.is_empty())
        .ok_or_else(|| MoodleError::Decode("login/token.php did not return a token".into()))?;

    Ok(ParsedToken {
        wstoken,
        privatetoken: payload.privatetoken.filter(|token| !token.is_empty()),
        signature: None,
    })
}

pub fn normalize_base_url(raw: &str) -> Result<String, MoodleError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(MoodleError::InvalidUrl("URL cannot be empty".into()));
    }
    let with_scheme = if trimmed.contains("://") {
        trimmed.to_owned()
    } else {
        format!("https://{trimmed}")
    };
    let mut parsed =
        Url::parse(&with_scheme).map_err(|err| MoodleError::InvalidUrl(err.to_string()))?;

    match parsed.scheme() {
        "http" | "https" => {}
        scheme => {
            return Err(MoodleError::InvalidUrl(format!(
                "unsupported scheme '{scheme}'"
            )));
        }
    }
    if parsed.host_str().is_none() {
        return Err(MoodleError::InvalidUrl("missing host".into()));
    }

    parsed.set_query(None);
    parsed.set_fragment(None);
    let cleaned = parsed.to_string();
    Ok(cleaned.trim_end_matches('/').to_owned())
}

pub fn generate_passport() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let pid = std::process::id();
    format!("{nanos}{pid}")
}

pub fn build_sso_launch_url(base_url: &str, passport: &str) -> Result<String, MoodleError> {
    let base_url = normalize_base_url(base_url)?;
    let mut url = Url::parse(&format!("{base_url}/admin/tool/mobile/launch.php"))
        .map_err(|err| MoodleError::InvalidUrl(err.to_string()))?;
    url.query_pairs_mut()
        .append_pair("service", MOBILE_SERVICE)
        .append_pair("passport", passport)
        .append_pair("urlscheme", "moodlemobile");
    Ok(url.into())
}

pub fn parse_token_input(raw: &str) -> Result<ParsedToken, MoodleError> {
    let trimmed = raw.trim().trim_matches(|ch| ch == '"' || ch == '\'');
    if trimmed.is_empty() {
        return Err(MoodleError::InvalidToken("input is empty".into()));
    }

    if let Some(encoded) = extract_mobile_token_payload(trimmed) {
        return decode_mobile_token_payload(&encoded);
    }

    // If the user pasted just the base64 payload directly, try decoding it as signature:::wstoken.
    if let Ok(parsed) = decode_mobile_token_payload(trimmed) {
        return Ok(parsed);
    }

    // Otherwise accept a raw wstoken (typically 32-char hex string) as long as it has no whitespace.
    if !trimmed.chars().any(char::is_whitespace) && !trimmed.contains("://") {
        return Ok(ParsedToken {
            wstoken: trimmed.to_owned(),
            privatetoken: None,
            signature: None,
        });
    }

    Err(MoodleError::InvalidToken(
        "expected a moodlemobile://token=... URL or a raw wstoken".into(),
    ))
}

fn extract_mobile_token_payload(input: &str) -> Option<String> {
    let (_, after_prefix) = input.split_once("token=")?;
    let token_part = after_prefix
        .split(['&', '#', ' '])
        .next()
        .unwrap_or_default();
    if token_part.is_empty() {
        return None;
    }
    Some(percent_decode(token_part))
}

fn decode_mobile_token_payload(encoded: &str) -> Result<ParsedToken, MoodleError> {
    let decoded_bytes = STANDARD
        .decode(encoded)
        .or_else(|_| STANDARD_NO_PAD.decode(encoded))
        .or_else(|_| URL_SAFE.decode(encoded))
        .or_else(|_| URL_SAFE_NO_PAD.decode(encoded))
        .map_err(|_| MoodleError::InvalidToken("could not base64-decode mobile token".into()))?;

    let decoded = String::from_utf8(decoded_bytes)
        .map_err(|_| MoodleError::InvalidToken("decoded mobile token is not valid UTF-8".into()))?;

    let parts: Vec<&str> = decoded.split(":::").collect();
    if parts.len() < 2 || parts.len() > 3 {
        return Err(MoodleError::InvalidToken(
            "decoded mobile token does not match signature:::wstoken format".into(),
        ));
    }

    let signature = parts[0].trim();
    let wstoken = parts[1].trim();
    if wstoken.is_empty() {
        return Err(MoodleError::InvalidToken("decoded wstoken is empty".into()));
    }
    let privatetoken = parts
        .get(2)
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
        .map(str::to_owned);

    Ok(ParsedToken {
        wstoken: wstoken.to_owned(),
        privatetoken,
        signature: (!signature.is_empty()).then(|| signature.to_owned()),
    })
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2]))
        {
            out.push((hi << 4) | lo);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn check_api_error(value: &serde_json::Value) -> Result<(), MoodleError> {
    let Some(object) = value.as_object() else {
        return Ok(());
    };
    if object.contains_key("exception") || object.contains_key("errorcode") {
        let errorcode = object
            .get("errorcode")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_owned();
        let message = object
            .get("message")
            .and_then(|v| v.as_str())
            .or_else(|| object.get("exception").and_then(|v| v.as_str()))
            .unwrap_or("unknown error")
            .to_owned();
        return Err(MoodleError::Api { errorcode, message });
    }
    Ok(())
}

fn build_http_client() -> Result<Client, MoodleError> {
    Client::builder()
        .user_agent(USER_AGENT)
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(MoodleError::Http)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_base_url_handles_bare_hosts_and_trailing_slashes() {
        assert_eq!(
            normalize_base_url("skos.ii.uni.wroc.pl/").unwrap(),
            "https://skos.ii.uni.wroc.pl"
        );
        assert_eq!(
            normalize_base_url("https://example.edu/moodle/?foo=bar#top").unwrap(),
            "https://example.edu/moodle"
        );
        assert!(normalize_base_url("ftp://example.edu").is_err());
        assert!(normalize_base_url("   ").is_err());
    }

    #[test]
    fn parse_token_input_decodes_two_and_three_part_mobile_urls() {
        let two_part = STANDARD.encode("sig123:::wstoken_abc");
        let parsed = parse_token_input(&format!("moodlemobile://token={two_part}")).unwrap();
        assert_eq!(
            parsed,
            ParsedToken {
                wstoken: "wstoken_abc".into(),
                privatetoken: None,
                signature: Some("sig123".into()),
            }
        );

        let three_part = STANDARD.encode("sig123:::wstoken_abc:::priv_xyz");
        let parsed = parse_token_input(&format!("moodlemobile://token={three_part}")).unwrap();
        assert_eq!(
            parsed,
            ParsedToken {
                wstoken: "wstoken_abc".into(),
                privatetoken: Some("priv_xyz".into()),
                signature: Some("sig123".into()),
            }
        );
    }

    #[test]
    fn parse_token_input_handles_percent_encoding_and_raw_tokens() {
        let encoded = STANDARD.encode("sig:::tok123").replace('=', "%3D");
        let parsed = parse_token_input(&format!("moodlemobile://token={encoded}")).unwrap();
        assert_eq!(parsed.wstoken, "tok123");

        let raw = parse_token_input("0123456789abcdef0123456789abcdef").unwrap();
        assert_eq!(raw.wstoken, "0123456789abcdef0123456789abcdef");
        assert_eq!(raw.privatetoken, None);
    }

    #[test]
    fn build_sso_launch_url_formats_query() {
        let url = build_sso_launch_url("skos.ii.uni.wroc.pl", "42").unwrap();
        assert_eq!(
            url,
            "https://skos.ii.uni.wroc.pl/admin/tool/mobile/launch.php?service=moodle_mobile_app&passport=42&urlscheme=moodlemobile"
        );
    }

    #[test]
    fn check_api_error_detects_moodle_exception_payload() {
        let err = serde_json::json!({
            "exception": "moodle_exception",
            "errorcode": "invalidtoken",
            "message": "Invalid token - token not found"
        });
        assert!(matches!(
            check_api_error(&err),
            Err(MoodleError::Api { errorcode, .. }) if errorcode == "invalidtoken"
        ));
    }
}
