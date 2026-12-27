use url::Url;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RepositoryRef {
    pub host: String,
    pub path: String,
    pub url: String,
}

pub fn parse_repository_url(raw: &str) -> Option<RepositoryRef> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let normalized = normalize_input(trimmed)?;
    let parsed = Url::parse(&normalized).ok()?;
    if parsed.scheme() != "https" && parsed.scheme() != "http" {
        return None;
    }
    let host = parsed.host_str()?.trim().to_ascii_lowercase();
    if host.is_empty() {
        return None;
    }
    let mut parts = parsed
        .path_segments()?
        .filter(|part| !part.is_empty())
        .map(str::to_owned)
        .collect::<Vec<_>>();
    if parts.len() < 2 {
        return None;
    }
    if let Some(last) = parts.last_mut()
        && let Some(stripped) = last.strip_suffix(".git")
    {
        *last = stripped.to_owned();
    }
    if parts.iter().any(|part| part.is_empty()) {
        return None;
    }
    let path = if host == "github.com" {
        format!(
            "{}/{}",
            parts[0].to_ascii_lowercase(),
            parts[1].to_ascii_lowercase()
        )
    } else {
        format!("{}/{}", parts[0], parts[1])
    };
    Some(RepositoryRef {
        url: format!("https://{host}/{path}"),
        host,
        path,
    })
}

fn normalize_input(raw: &str) -> Option<String> {
    if let Some(rest) = raw.strip_prefix("git@") {
        let (host, path) = rest.split_once(':')?;
        return Some(format!("https://{host}/{path}"));
    }
    if let Some(rest) = raw.strip_prefix("git+") {
        return Some(rest.to_owned());
    }
    if raw.contains("://") {
        return Some(raw.to_owned());
    }
    if raw.contains('/') {
        return Some(format!("https://{raw}"));
    }
    None
}
