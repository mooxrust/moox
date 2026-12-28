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
    let host = forge_host(parsed.host_str()?.trim());
    if host.is_empty() {
        return None;
    }
    let mut parts = parsed
        .path_segments()?
        .filter(|part| !part.is_empty())
        .map(str::to_owned)
        .collect::<Vec<_>>();
    if let Some(index) = parts.iter().position(|part| part == "-") {
        parts.truncate(index);
    }
    if let Some(last) = parts.last_mut()
        && let Some(stripped) = last.strip_suffix(".git")
    {
        *last = stripped.to_owned();
    }
    if parts.iter().any(|part| part.is_empty()) {
        return None;
    }
    let path = repository_path(&host, &parts)?;
    Some(RepositoryRef {
        url: format!("https://{host}/{path}"),
        host,
        path,
    })
}

fn forge_host(host: &str) -> String {
    let host = host.to_ascii_lowercase();
    match host.as_str() {
        "www.github.com" => "github.com".to_owned(),
        "www.gitlab.com" => "gitlab.com".to_owned(),
        "www.bitbucket.org" => "bitbucket.org".to_owned(),
        _ => host,
    }
}

fn repository_path(host: &str, parts: &[String]) -> Option<String> {
    if host == "github.com" || host == "bitbucket.org" {
        if parts.len() < 2 {
            return None;
        }
        let owner = if host == "github.com" {
            parts[0].to_ascii_lowercase()
        } else {
            parts[0].clone()
        };
        let name = if host == "github.com" {
            parts[1].to_ascii_lowercase()
        } else {
            parts[1].clone()
        };
        return Some(format!("{owner}/{name}"));
    }
    if parts.len() < 2 {
        return None;
    }
    Some(parts.join("/"))
}

fn normalize_input(raw: &str) -> Option<String> {
    if let Some(rest) = raw.strip_prefix("git+") {
        return normalize_input(rest);
    }
    if let Some(url) = forge_shorthand(raw) {
        return Some(url);
    }
    if let Some(rest) = raw.strip_prefix("git@") {
        let (host, path) = rest.split_once(':')?;
        return Some(format!("https://{host}/{path}"));
    }
    if let Some(rest) = raw.strip_prefix("git://") {
        return Some(format!("https://{rest}"));
    }
    if let Some(rest) = raw.strip_prefix("ssh://") {
        return Some(format!("https://{rest}"));
    }
    if raw.contains("://") {
        return Some(raw.to_owned());
    }
    if let Some((first, rest)) = raw.split_once('/') {
        if first.contains('.') {
            return Some(format!("https://{raw}"));
        }
        if !first.is_empty() && !first.starts_with('@') && !rest.is_empty() && !rest.contains('/') {
            return Some(format!("https://github.com/{raw}"));
        }
    }
    None
}

fn forge_shorthand(raw: &str) -> Option<String> {
    let (forge, path) = raw.split_once(':')?;
    if path.is_empty() || path.contains("://") {
        return None;
    }
    let host = match forge {
        "github" => "github.com",
        "gitlab" => "gitlab.com",
        "bitbucket" => "bitbucket.org",
        _ => return None,
    };
    Some(format!("https://{host}/{path}"))
}
