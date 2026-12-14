use participantes::ParticipantId;
use thiserror::Error;

pub const TITLE_MAX: usize = 120;
pub const DESCRIPTION_MAX: usize = 1000;
pub const LINK_MAX: usize = 600;

/// Texto crudo del formulario; vacío = sin valor.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WishDraft {
    pub title: String,
    pub description: String,
    pub link: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidWish {
    pub title: String,
    pub description: Option<String>,
    pub link: Option<String>,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct WishId(pub String);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wish {
    pub id: WishId,
    pub participant: ParticipantId,
    pub title: String,
    pub description: Option<String>,
    pub link: Option<String>,
    pub image_url: Option<String>,
    pub created_at: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum WishError {
    #[error("Ponle un título a tu deseo")]
    TitleRequired,
    #[error("El título es muy largo (máximo 120 caracteres)")]
    TitleTooLong,
    #[error("La descripción es muy larga (máximo 1000 caracteres)")]
    DescriptionTooLong,
    #[error("El enlace es muy largo (máximo 600 caracteres)")]
    LinkTooLong,
    #[error("El enlace no es válido; debe empezar con http o https")]
    LinkInvalid,
    #[error("No reconocemos a ese participante")]
    UnknownParticipant,
}

impl WishDraft {
    pub fn validate(&self) -> Result<ValidWish, WishError> {
        let title = self.title.trim();
        if title.is_empty() {
            return Err(WishError::TitleRequired);
        }
        if title.chars().count() > TITLE_MAX {
            return Err(WishError::TitleTooLong);
        }

        let description = non_empty(&self.description);
        if description.is_some_and(|d| d.chars().count() > DESCRIPTION_MAX) {
            return Err(WishError::DescriptionTooLong);
        }

        let link = non_empty(&self.link).map(normalize_link).transpose()?;
        if link.as_ref().is_some_and(|l| l.chars().count() > LINK_MAX) {
            return Err(WishError::LinkTooLong);
        }

        Ok(ValidWish {
            title: title.to_string(),
            description: description.map(str::to_string),
            link,
        })
    }
}

fn non_empty(text: &str) -> Option<&str> {
    let text = text.trim();
    (!text.is_empty()).then_some(text)
}

/// Antepone `https://` si falta el esquema y acepta solo http/https.
/// Devuelve la URL normalizada (esquema en minúsculas).
fn normalize_link(raw: &str) -> Result<String, WishError> {
    let candidate = if has_scheme_with_slashes(raw) {
        raw.to_string()
    } else if has_scheme_prefix(raw) {
        // p. ej. `javascript:alert(1)`: no es un enlace web.
        return Err(WishError::LinkInvalid);
    } else {
        format!("https://{raw}")
    };
    let url = url::Url::parse(&candidate).map_err(|_| WishError::LinkInvalid)?;
    match url.scheme() {
        "http" | "https" => Ok(url.as_str().to_string()),
        _ => Err(WishError::LinkInvalid),
    }
}

/// `esquema://` justo al inicio: `[A-Za-z][A-Za-z0-9+.-]*` seguido de `://`.
fn has_scheme_with_slashes(raw: &str) -> bool {
    let Some((scheme, _)) = raw.split_once("://") else {
        return false;
    };
    let mut chars = scheme.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '.' | '-'))
}

/// `esquema:` = letras seguidas de `:` antes de cualquier `/` o `.`.
fn has_scheme_prefix(raw: &str) -> bool {
    let head = raw.split(['/', '.']).next().unwrap_or("");
    head.split_once(':').is_some_and(|(scheme, _)| {
        !scheme.is_empty() && scheme.chars().all(|c| c.is_ascii_alphabetic())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft(title: &str, description: &str, link: &str) -> WishDraft {
        WishDraft {
            title: title.into(),
            description: description.into(),
            link: link.into(),
        }
    }

    #[test]
    fn blank_title_is_rejected() {
        assert_eq!(
            draft("   ", "", "").validate(),
            Err(WishError::TitleRequired)
        );
    }

    #[test]
    fn title_of_120_emojis_is_ok() {
        let v = draft(&"🎁".repeat(120), "", "").validate().unwrap();
        assert_eq!(v.title.chars().count(), 120);
    }

    #[test]
    fn title_of_121_chars_is_too_long() {
        assert_eq!(
            draft(&"á".repeat(121), "", "").validate(),
            Err(WishError::TitleTooLong)
        );
    }

    #[test]
    fn description_over_1000_rejected() {
        assert_eq!(
            draft("Taza", &"a".repeat(1001), "").validate(),
            Err(WishError::DescriptionTooLong)
        );
    }

    #[test]
    fn empty_optional_fields_are_none() {
        let v = draft("Taza", "  ", "").validate().unwrap();
        assert_eq!(v.description, None);
        assert_eq!(v.link, None);
    }

    #[test]
    fn link_without_scheme_gets_https() {
        let v = draft("Taza", "", "www.falabella.com.pe/x")
            .validate()
            .unwrap();
        assert_eq!(v.link.as_deref(), Some("https://www.falabella.com.pe/x"));
    }

    #[test]
    fn capitalized_scheme_is_normalized() {
        let v = draft("Libro", "", "Https://Example.com/x")
            .validate()
            .unwrap();
        assert!(v.link.unwrap().starts_with("https://"));
    }

    #[test]
    fn schemeless_link_with_url_in_query_gets_https() {
        let v = draft("Libro", "", "www.x.com/r?u=https://y.com")
            .validate()
            .unwrap();
        assert_eq!(
            v.link.as_deref(),
            Some("https://www.x.com/r?u=https://y.com")
        );
    }

    #[test]
    fn javascript_link_is_rejected() {
        assert_eq!(
            draft("Taza", "", "javascript:alert(1)").validate(),
            Err(WishError::LinkInvalid)
        );
    }

    #[test]
    fn ftp_link_is_rejected() {
        assert_eq!(
            draft("Taza", "", "ftp://a.com").validate(),
            Err(WishError::LinkInvalid)
        );
    }

    #[test]
    fn link_over_600_rejected() {
        let long = format!("https://a.com/{}", "x".repeat(600));
        assert_eq!(
            draft("Taza", "", &long).validate(),
            Err(WishError::LinkTooLong)
        );
    }
}
