use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct TenantId(String);

impl TenantId {
    pub fn parse(value: impl AsRef<str>) -> laravel::Result<Self> {
        let value = value.as_ref();
        if value.is_empty() || value.len() > 51 {
            return Err(laravel::Error::msg("tenant id must be 1 to 51 characters"));
        }
        if !value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        {
            return Err(laravel::Error::msg(
                "tenant id may contain only lowercase letters, digits and hyphens",
            ));
        }
        if value.starts_with('-') || value.ends_with('-') {
            return Err(laravel::Error::msg(
                "tenant id must not start or end with a hyphen",
            ));
        }
        Ok(Self(value.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn database_name(&self) -> String {
        format!("moox_tenant_{}", self.0.replace('-', "_"))
    }
}

impl fmt::Display for TenantId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
