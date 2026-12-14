//! Pure URL builders for PostgREST and Storage.

use crate::config::SupabaseConfig;

/// Percent-encodes everything except RFC 3986 unreserved characters.
fn encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for b in value.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn decode(value: &str) -> Option<String> {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = value.get(i + 1..i + 3)?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

fn encode_path(path: &str) -> String {
    path.split('/').map(encode).collect::<Vec<_>>().join("/")
}

pub fn table(cfg: &SupabaseConfig) -> String {
    format!("{}/rest/v1/deseos", cfg.url)
}

pub fn list_for(cfg: &SupabaseConfig, participant: &str) -> String {
    format!(
        "{}?participante_id=eq.{}&order=creado_en.desc",
        table(cfg),
        encode(participant)
    )
}

pub fn counts(cfg: &SupabaseConfig) -> String {
    format!("{}?select=participante_id", table(cfg))
}

pub fn by_id(cfg: &SupabaseConfig, id: &str) -> String {
    format!("{}?id=eq.{}", table(cfg), encode(id))
}

pub fn object(cfg: &SupabaseConfig, path: &str) -> String {
    format!(
        "{}/storage/v1/object/imagenes/{}",
        cfg.url,
        encode_path(path)
    )
}

pub fn public_object(cfg: &SupabaseConfig, path: &str) -> String {
    format!(
        "{}/storage/v1/object/public/imagenes/{}",
        cfg.url,
        encode_path(path)
    )
}

/// Object path inside the bucket, if `url` is one of our public image URLs.
pub fn path_from_public_url(cfg: &SupabaseConfig, url: &str) -> Option<String> {
    let prefix = public_object(cfg, "");
    let rest = url.strip_prefix(prefix.as_str())?;
    if rest.is_empty() {
        return None;
    }
    decode(rest)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> SupabaseConfig {
        SupabaseConfig::new("https://x.supabase.co", "k")
    }

    #[test]
    fn list_url_filters_and_orders() {
        let url = list_for(&cfg(), "javier-javicho");
        assert!(url.contains("participante_id=eq.javier-javicho"));
        assert!(url.contains("order=creado_en.desc"));
    }

    #[test]
    fn trailing_slash_in_config_is_removed() {
        let c = SupabaseConfig::new("https://x.supabase.co/", "k");
        assert_eq!(table(&c), "https://x.supabase.co/rest/v1/deseos");
    }

    #[test]
    fn public_url_roundtrips_to_path() {
        let url = public_object(&cfg(), "a.webp");
        assert_eq!(
            path_from_public_url(&cfg(), &url),
            Some("a.webp".to_string())
        );
    }

    #[test]
    fn foreign_url_has_no_path() {
        assert_eq!(
            path_from_public_url(
                &cfg(),
                "https://evil.example/storage/v1/object/public/imagenes/a.webp"
            ),
            None
        );
    }
}
