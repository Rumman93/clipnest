use base64::{engine::general_purpose::STANDARD, Engine};

use crate::error::{ClipNestError, Result};

pub fn apply(input: &str, operation: &str) -> Result<String> {
    match operation {
        "uppercase" => Ok(input.to_uppercase()),
        "lowercase" => Ok(input.to_lowercase()),
        "titlecase" => Ok(input
            .split_whitespace()
            .map(|word| {
                let mut chars = word.chars();
                match chars.next() {
                    Some(first) => first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase(),
                    None => String::new(),
                }
            })
            .collect::<Vec<_>>()
            .join(" ")),
        "trim" => Ok(input.trim().to_string()),
        "remove-duplicate-lines" => {
            let mut seen = std::collections::HashSet::new();
            Ok(input
                .lines()
                .filter(|line| seen.insert((*line).to_string()))
                .collect::<Vec<_>>()
                .join("\n"))
        }
        "sort-lines" => {
            let mut lines: Vec<_> = input.lines().collect();
            lines.sort_by_key(|line| line.to_lowercase());
            Ok(lines.join("\n"))
        }
        "json-pretty" => {
            let value: serde_json::Value = serde_json::from_str(input)
                .map_err(|error| ClipNestError::InvalidInput(error.to_string()))?;
            Ok(serde_json::to_string_pretty(&value)?)
        }
        "json-minify" => {
            let value: serde_json::Value = serde_json::from_str(input)
                .map_err(|error| ClipNestError::InvalidInput(error.to_string()))?;
            Ok(serde_json::to_string(&value)?)
        }
        "base64-encode" => Ok(STANDARD.encode(input.as_bytes())),
        "base64-decode" => {
            let bytes = STANDARD
                .decode(input.trim())
                .map_err(|error| ClipNestError::InvalidInput(error.to_string()))?;
            String::from_utf8(bytes).map_err(|error| ClipNestError::InvalidInput(error.to_string()))
        }
        "url-encode" => Ok(urlencoding::encode(input).into_owned()),
        "url-decode" => urlencoding::decode(input)
            .map(|value| value.into_owned())
            .map_err(|error| ClipNestError::InvalidInput(error.to_string())),
        "escape-json" => Ok(serde_json::to_string(input)?.trim_matches('"').to_string()),
        "unescape-json" => serde_json::from_str::<String>(&format!("\"{}\"", input))
            .map_err(|error| ClipNestError::InvalidInput(error.to_string())),
        _ => Err(ClipNestError::InvalidInput(format!("unknown transform: {operation}"))),
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_json() {
        let output = apply(r#"{"a":1}"#, "json-pretty").unwrap();
        assert!(output.contains("\n"));
    }

    #[test]
    fn removes_duplicate_lines() {
        assert_eq!(apply("a\na\nb", "remove-duplicate-lines").unwrap(), "a\nb");
    }
}
