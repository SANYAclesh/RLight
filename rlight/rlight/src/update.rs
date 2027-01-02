//! Перевірка нових версій у GitHub Releases. Нічого не завантажує й не запускає.

/// `власник/репозиторій`; GitHub Actions підставляє його під час збірки.
pub const REPO: Option<&str> = option_env!("RLIGHT_REPO");
pub const CURRENT: &str = env!("CARGO_PKG_VERSION");

/// (1.2.3, номер бети); реліз без бети новіший за будь-яку його бету.
fn parse(v: &str) -> Option<(u32, u32, u32, u32)> {
    let v = v.trim().trim_start_matches('v');
    let (core, pre) = match v.split_once('-') {
        Some((core, pre)) => (core, pre.rsplit('.').next()?.parse().ok()?),
        None => (v, u32::MAX),
    };
    let mut it = core.split('.').map(|n| n.parse::<u32>().ok());
    Some((it.next()??, it.next()??, it.next()??, pre))
}

pub fn is_newer(tag: &str, current: &str) -> bool {
    matches!((parse(tag), parse(current)), (Some(a), Some(b)) if a > b)
}

/// Найновіший тег із відповіді `/repos/{repo}/releases`, якщо він новіший за поточний.
pub fn newest(json: &str, current: &str) -> Option<String> {
    let list: Vec<serde_json::Value> = serde_json::from_str(json).ok()?;
    list.iter()
        .filter(|r| !r["draft"].as_bool().unwrap_or(false))
        .filter_map(|r| r["tag_name"].as_str())
        .filter(|tag| is_newer(tag, current))
        .max_by_key(|tag| parse(tag))
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert!(is_newer("v1.0.0-beta.4", "1.0.0-beta.3"));
        assert!(is_newer("v1.0.0", "1.0.0-beta.9"));
        assert!(!is_newer("v1.0.0-beta.3", "1.0.0-beta.3"));
        assert!(!is_newer("nightly", "1.0.0"));
        let json = r#"[{"tag_name":"v1.0.1"},{"tag_name":"v1.2.0","draft":true},{"tag_name":"v1.1.0"}]"#;
        assert_eq!(newest(json, "1.0.0").as_deref(), Some("v1.1.0"));
    }
}
