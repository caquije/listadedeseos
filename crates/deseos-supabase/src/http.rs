//! gloo-net implementation of the ports (browser only).

use std::collections::HashMap;

use async_trait::async_trait;
use deseos::{ImageStorage, ImageUpload, PortError, ValidWish, Wish, WishId, WishRepository};
use gloo_net::http::{Request, RequestBuilder, Response};
use participantes::ParticipantId;
use serde_json::Value;

use crate::config::SupabaseConfig;
use crate::endpoints;
use crate::rows::{self, WishRow};

fn net(e: impl std::fmt::Display) -> PortError {
    PortError(format!("network: {e}"))
}

fn with_auth(b: RequestBuilder, cfg: &SupabaseConfig) -> RequestBuilder {
    let b = b.header("apikey", &cfg.anon_key);
    match cfg.bearer() {
        Some(value) => b.header("Authorization", &value),
        None => b,
    }
}

async fn checked(resp: Response) -> Result<Response, PortError> {
    if resp.ok() {
        return Ok(resp);
    }
    let status = resp.status();
    let body = resp.text().await.unwrap_or_default();
    Err(PortError(format!("HTTP {status}: {body}")))
}

async fn json_rows(resp: Response) -> Result<Vec<WishRow>, PortError> {
    let text = checked(resp).await?.text().await.map_err(net)?;
    serde_json::from_str(&text).map_err(|e| PortError(format!("bad response: {e}")))
}

async fn send_json(
    b: RequestBuilder,
    cfg: &SupabaseConfig,
    body: &Value,
) -> Result<Response, PortError> {
    with_auth(b, cfg)
        .header("Content-Type", "application/json")
        .header("Prefer", "return=representation")
        .body(body.to_string())
        .map_err(net)?
        .send()
        .await
        .map_err(net)
}

fn first_wish(rows: Vec<WishRow>) -> Result<Wish, PortError> {
    rows.into_iter()
        .next()
        .and_then(rows::to_domain)
        .ok_or_else(|| PortError("empty response".to_string()))
}

pub struct SupabaseWishRepository {
    cfg: SupabaseConfig,
}

impl SupabaseWishRepository {
    pub fn new(cfg: SupabaseConfig) -> Self {
        Self { cfg }
    }
}

#[async_trait(?Send)]
impl WishRepository for SupabaseWishRepository {
    async fn list_for(&self, p: ParticipantId) -> Result<Vec<Wish>, PortError> {
        let url = endpoints::list_for(&self.cfg, p.as_str());
        let resp = with_auth(Request::get(&url), &self.cfg)
            .send()
            .await
            .map_err(net)?;
        Ok(json_rows(resp)
            .await?
            .into_iter()
            .filter_map(rows::to_domain)
            .collect())
    }

    async fn counts(&self) -> Result<HashMap<ParticipantId, usize>, PortError> {
        let url = endpoints::counts(&self.cfg);
        let resp = with_auth(Request::get(&url), &self.cfg)
            .send()
            .await
            .map_err(net)?;
        let text = checked(resp).await?.text().await.map_err(net)?;
        let items: Vec<Value> =
            serde_json::from_str(&text).map_err(|e| PortError(format!("bad response: {e}")))?;
        let mut counts = HashMap::new();
        for item in items {
            let id = item.get("participante_id").and_then(Value::as_str);
            if let Some(p) = id.and_then(participantes::find) {
                *counts.entry(p.id).or_insert(0) += 1;
            }
        }
        Ok(counts)
    }

    async fn insert(
        &self,
        p: ParticipantId,
        w: &ValidWish,
        image_url: Option<String>,
    ) -> Result<Wish, PortError> {
        let body = rows::insert_body(p, w, image_url);
        let resp = send_json(
            Request::post(&endpoints::table(&self.cfg)),
            &self.cfg,
            &body,
        )
        .await?;
        first_wish(json_rows(resp).await?)
    }

    async fn update(
        &self,
        id: &WishId,
        w: &ValidWish,
        image_url: Option<String>,
    ) -> Result<Wish, PortError> {
        let body = rows::update_body(w, image_url);
        let resp = send_json(
            Request::patch(&endpoints::by_id(&self.cfg, &id.0)),
            &self.cfg,
            &body,
        )
        .await?;
        first_wish(json_rows(resp).await?)
    }

    async fn delete(&self, id: &WishId) -> Result<(), PortError> {
        let url = endpoints::by_id(&self.cfg, &id.0);
        let resp = with_auth(Request::delete(&url), &self.cfg)
            .send()
            .await
            .map_err(net)?;
        checked(resp).await.map(|_| ())
    }
}

pub struct SupabaseImageStorage {
    cfg: SupabaseConfig,
}

impl SupabaseImageStorage {
    pub fn new(cfg: SupabaseConfig) -> Self {
        Self { cfg }
    }
}

fn random_file_name(content_type: &str) -> Result<String, PortError> {
    let uuid = web_sys::window()
        .ok_or_else(|| PortError("no window".to_string()))?
        .crypto()
        .map_err(|_| PortError("no crypto".to_string()))?
        .random_uuid();
    let ext = if content_type == "image/webp" {
        "webp"
    } else {
        "jpg"
    };
    Ok(format!("{uuid}.{ext}"))
}

#[async_trait(?Send)]
impl ImageStorage for SupabaseImageStorage {
    async fn upload(&self, img: ImageUpload) -> Result<String, PortError> {
        let name = random_file_name(&img.content_type)?;
        let bytes = js_sys::Uint8Array::from(img.bytes.as_slice());
        let resp = with_auth(
            Request::post(&endpoints::object(&self.cfg, &name)),
            &self.cfg,
        )
        .header("Content-Type", &img.content_type)
        .body(bytes)
        .map_err(net)?
        .send()
        .await
        .map_err(net)?;
        checked(resp).await?;
        Ok(endpoints::public_object(&self.cfg, &name))
    }

    async fn delete(&self, url: &str) -> Result<(), PortError> {
        let path = endpoints::path_from_public_url(&self.cfg, url)
            .ok_or_else(|| PortError(format!("not a storage url: {url}")))?;
        let resp = with_auth(
            Request::delete(&endpoints::object(&self.cfg, &path)),
            &self.cfg,
        )
        .send()
        .await
        .map_err(net)?;
        checked(resp).await.map(|_| ())
    }
}
