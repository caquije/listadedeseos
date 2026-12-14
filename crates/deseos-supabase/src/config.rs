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
