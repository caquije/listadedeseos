//! Row shape of `public.deseos` and its mapping to the domain.

use deseos::{ValidWish, Wish, WishId};
use participantes::ParticipantId;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WishRow {
    pub id: String,
    pub participante_id: String,
    pub titulo: String,
    #[serde(default)]
    pub descripcion: Option<String>,
    #[serde(default)]
    pub enlace: Option<String>,
    #[serde(default)]
    pub imagen_url: Option<String>,
    pub creado_en: String,
}

/// `None` when the participant is not in the directory (row is discarded).
pub fn to_domain(row: WishRow) -> Option<Wish> {
    let participant = participantes::find(&row.participante_id)?.id;
    Some(Wish {
        id: WishId(row.id),
        participant,
        title: row.titulo,
        description: row.descripcion,
        link: row.enlace,
        image_url: row.imagen_url,
        created_at: row.creado_en,
    })
}

pub fn insert_body(p: ParticipantId, w: &ValidWish, image_url: Option<String>) -> Value {
    json!({
        "participante_id": p.as_str(),
        "titulo": w.title,
        "descripcion": w.description,
        "enlace": w.link,
        "imagen_url": image_url,
    })
}

pub fn update_body(w: &ValidWish, image_url: Option<String>) -> Value {
    json!({
        "titulo": w.title,
        "descripcion": w.description,
        "enlace": w.link,
        "imagen_url": image_url,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn null_optional_fields_map_to_none() {
        let row: WishRow = serde_json::from_str(
            r#"{"id":"1","participante_id":"javier-javicho","titulo":"Libro","descripcion":null,"enlace":null,"imagen_url":null,"creado_en":"2026-12-01T00:00:00Z"}"#,
        )
        .unwrap();
        let w = to_domain(row).unwrap();
        assert_eq!((w.description, w.link, w.image_url), (None, None, None));
    }

    #[test]
    fn unknown_participant_row_is_dropped() {
        let row = WishRow {
            id: "1".into(),
            participante_id: "nadie".into(),
            titulo: "x".into(),
            descripcion: None,
            enlace: None,
            imagen_url: None,
            creado_en: "t".into(),
        };
        assert!(to_domain(row).is_none());
    }

    #[test]
    fn insert_body_uses_column_names() {
        let w = deseos::ValidWish {
            title: "T".into(),
            description: None,
            link: None,
        };
        let b = insert_body(participantes::find("javier-javicho").unwrap().id, &w, None);
        let obj = b.as_object().unwrap();
        for k in [
            "participante_id",
            "titulo",
            "descripcion",
            "enlace",
            "imagen_url",
        ] {
            assert!(obj.contains_key(k), "missing {k}");
        }
    }
}
