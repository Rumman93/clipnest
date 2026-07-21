use once_cell::sync::Lazy;
use regex::Regex;
use std::path::Path;

use crate::models::AppSettings;

static URL_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)^https?://[^\s]+$").unwrap());
static JWT_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"\beyJ[a-zA-Z0-9_-]{10,}\.[a-zA-Z0-9_-]{10,}\.[a-zA-Z0-9_-]{5,}\b").unwrap());
static PRIVATE_KEY_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"-----BEGIN (?:RSA |EC |OPENSSH )?PRIVATE KEY-----").unwrap());
static BEARER_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)\bBearer\s+[A-Za-z0-9._~+/=-]{16,}").unwrap());
static AWS_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"\b(?:AKIA|ASIA)[A-Z0-9]{16}\b").unwrap());
static CONNECTION_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)\b(?:postgres(?:ql)?|mysql|mongodb(?:\+srv)?|redis)://[^\s]+:[^\s]+@").unwrap());
static ASSIGNMENT_SECRET_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?im)^\s*(?:password|passwd|secret|api[_-]?key|access[_-]?token|private[_-]?key)\s*[:=]\s*\S{6,}").unwrap());
static OTP_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)\b(?:otp|verification code|security code)\D{0,12}(\d{4,8})\b").unwrap());
static CARD_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"\b(?:\d[ -]*?){13,19}\b").unwrap());

pub fn classify_text(text: &str, capture_files: bool) -> String {
    let trimmed = text.trim();
    if URL_RE.is_match(trimmed) {
        return "link".into();
    }
    if serde_json::from_str::<serde_json::Value>(trimmed).is_ok() {
        return "json".into();
    }
    if capture_files && looks_like_file(trimmed) {
        return "file".into();
    }
    if looks_like_code(trimmed) {
        return "code".into();
    }
    if trimmed.starts_with('<') && trimmed.ends_with('>') && trimmed.contains("</") {
        return "html".into();
    }
    "text".into()
}

pub fn is_sensitive(text: &str, settings: &AppSettings) -> bool {
    if JWT_RE.is_match(text)
        || PRIVATE_KEY_RE.is_match(text)
        || BEARER_RE.is_match(text)
        || AWS_RE.is_match(text)
        || CONNECTION_RE.is_match(text)
        || ASSIGNMENT_SECRET_RE.is_match(text)
        || OTP_RE.is_match(text)
        || CARD_RE.find_iter(text).any(|m| luhn_like(m.as_str()))
    {
        return true;
    }
    settings
        .custom_sensitive_patterns
        .iter()
        .filter_map(|pattern| Regex::new(pattern).ok())
        .any(|regex| regex.is_match(text))
}

pub fn app_is_excluded(source_app: Option<&str>, settings: &AppSettings) -> bool {
    let Some(source) = source_app else { return false };
    settings.excluded_apps.iter().any(|excluded| {
        !excluded.trim().is_empty() && source.to_lowercase().contains(&excluded.to_lowercase())
    })
}

fn looks_like_file(text: &str) -> bool {
    if text.starts_with("file://") {
        return true;
    }
    let lines: Vec<_> = text.lines().take(8).collect();
    !lines.is_empty()
        && lines.iter().all(|line| {
            let value = line.trim().trim_start_matches("file://");
            value.starts_with('/') || value.starts_with("~/") || Path::new(value).exists()
        })
}

fn looks_like_code(text: &str) -> bool {
    let indicators = [
        "public class ", "private ", "fn ", "let ", "const ", "import ", "export ",
        "SELECT ", "INSERT ", "UPDATE ", "DELETE ", "#!/", "def ", "async ",
        "=>", "{", "};", "</", "@Override", "package ", "#include ",
    ];
    let hits = indicators.iter().filter(|needle| text.contains(**needle)).count();
    hits >= 2 || (text.lines().count() > 2 && hits >= 1)
}

fn luhn_like(value: &str) -> bool {
    let digits: Vec<u32> = value.chars().filter_map(|c| c.to_digit(10)).collect();
    if digits.len() < 13 || digits.len() > 19 || digits.iter().all(|d| *d == digits[0]) {
        return false;
    }
    let sum: u32 = digits
        .iter()
        .rev()
        .enumerate()
        .map(|(index, digit)| {
            if index % 2 == 1 {
                let doubled = digit * 2;
                if doubled > 9 { doubled - 9 } else { doubled }
            } else {
                *digit
            }
        })
        .sum();
    sum % 10 == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_json_and_urls() {
        assert_eq!(classify_text("{\"a\":1}", true), "json");
        assert_eq!(classify_text("https://example.com", true), "link");
    }

    #[test]
    fn detects_private_keys() {
        assert!(is_sensitive("-----BEGIN PRIVATE KEY-----", &AppSettings::default()));
    }
}
