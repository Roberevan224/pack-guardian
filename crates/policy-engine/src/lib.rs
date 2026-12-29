//! Shared, versioned Pack Guardian policy model and validation.

use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Categories {
    #[serde(default = "enabled")]
    pub adult: bool,
    #[serde(default = "enabled")]
    pub gambling: bool,
    #[serde(default = "enabled")]
    pub malware: bool,
}

fn enabled() -> bool { true }

impl Default for Categories {
    fn default() -> Self {
        Self { adult: true, gambling: true, malware: true }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Policy {
    #[serde(default = "policy_version")]
    pub version: u32,
    #[serde(default = "enabled")]
    pub enabled: bool,
    #[serde(default)]
    pub categories: Categories,
    #[serde(default)]
    pub blocked_domains: Vec<String>,
    #[serde(default)]
    pub allowed_domains: Vec<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
}

fn policy_version() -> u32 { 1 }

impl Default for Policy {
    fn default() -> Self {
        Self {
            version: 1,
            enabled: true,
            categories: Categories::default(),
            blocked_domains: Vec::new(),
            allowed_domains: Vec::new(),
            updated_at: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PolicyError {
    InvalidDomain(String),
    TooManyDomains,
}

impl std::fmt::Display for PolicyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidDomain(value) => write!(f, "Invalid domain: {value}"),
            Self::TooManyDomains => write!(f, "A policy may contain at most 10,000 domains in each list"),
        }
    }
}

impl std::error::Error for PolicyError {}

/// Accepts hostnames only: no URL scheme, port, path, whitespace, or wildcard.
pub fn normalize_domain(input: &str) -> Result<String, PolicyError> {
    let value = input.trim().trim_end_matches('.').to_ascii_lowercase();
    if value.is_empty()
        || value.len() > 253
        || value.contains("://")
        || value.contains('/')
        || value.contains(':')
        || value.contains('*')
        || value.chars().any(char::is_whitespace)
    {
        return Err(PolicyError::InvalidDomain(input.to_owned()));
    }

    let valid = value.split('.').all(|label| {
        !label.is_empty()
            && label.len() <= 63
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    });
    if !valid || !value.contains('.') {
        return Err(PolicyError::InvalidDomain(input.to_owned()));
    }
    Ok(value)
}

impl Policy {
    pub fn normalize_and_validate(&mut self) -> Result<(), PolicyError> {
        if self.blocked_domains.len() > 10_000 || self.allowed_domains.len() > 10_000 {
            return Err(PolicyError::TooManyDomains);
        }
        let blocked = self.blocked_domains.iter()
            .map(|d| normalize_domain(d))
            .collect::<Result<BTreeSet<_>, _>>()?;
        let allowed = self.allowed_domains.iter()
            .map(|d| normalize_domain(d))
            .collect::<Result<BTreeSet<_>, _>>()?;
        self.version = 1;
        self.blocked_domains = blocked.into_iter().collect();
        self.allowed_domains = allowed.into_iter().collect();
        self.updated_at = Some(Utc::now().to_rfc3339());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_and_deduplicates_domains() {
        let mut policy = Policy::default();
        policy.blocked_domains = vec!["Example.COM".into(), "example.com".into()];
        policy.normalize_and_validate().unwrap();
        assert_eq!(policy.blocked_domains, vec!["example.com"]);
    }

    #[test]
    fn rejects_urls_and_wildcards() {
        assert!(normalize_domain("https://example.com").is_err());
        assert!(normalize_domain("*.example.com").is_err());
    }

    #[test]
    fn old_policy_fields_receive_safe_defaults() {
        let policy: Policy = serde_json::from_str(r#"{"blockedDomains":["example.com"]}"#).unwrap();
        assert!(policy.enabled);
        assert!(policy.categories.malware);
    }
}
