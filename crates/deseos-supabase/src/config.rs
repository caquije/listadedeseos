/// Public Supabase credentials, baked in at build time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SupabaseConfig {
    pub url: String,
    pub anon_key: String,
}

impl SupabaseConfig {
    pub fn new(url: &str, anon_key: &str) -> Self {
        Self {
            url: url.trim_end_matches('/').to_string(),
            anon_key: anon_key.to_string(),
        }
    }

    /// Valor de `Authorization`: solo las claves JWT (`eyJ…`, anon heredada) lo llevan;
    /// la clave publicable (`sb_publishable_…`) va únicamente en `apikey`.
    pub fn bearer(&self) -> Option<String> {
        self.anon_key
            .starts_with("eyJ")
            .then(|| format!("Bearer {}", self.anon_key))
    }

    /// Reads `SUPABASE_URL` and `SUPABASE_ANON_KEY` from the build environment.
    pub fn from_build_env() -> Option<Self> {
        let url = option_env!("SUPABASE_URL")?;
        let key = option_env!("SUPABASE_ANON_KEY")?;
        if url.is_empty() || key.is_empty() {
            return None;
        }
        Some(Self::new(url, key))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn publishable_key_sends_no_bearer() {
        let cfg = SupabaseConfig::new("https://x.supabase.co", "sb_publishable_abc");
        assert_eq!(cfg.bearer(), None);
    }

    #[test]
    fn legacy_jwt_key_sends_bearer() {
        let cfg = SupabaseConfig::new("https://x.supabase.co", "eyJhbGciOi.payload.sig");
        assert_eq!(
            cfg.bearer().as_deref(),
            Some("Bearer eyJhbGciOi.payload.sig")
        );
    }
}
