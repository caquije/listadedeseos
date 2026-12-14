use std::collections::HashMap;

use async_trait::async_trait;
use participantes::ParticipantId;

use crate::domain::{ValidWish, Wish, WishId};

/// Technical failure of an adapter. The message is meant for logs, not for people.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortError(pub String);

/// Image ready to upload; `content_type` is `"image/webp"` or `"image/jpeg"`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageUpload {
    pub bytes: Vec<u8>,
    pub content_type: String,
}

#[async_trait(?Send)]
pub trait WishRepository {
    /// Wishes of one participant, newest first.
    async fn list_for(&self, p: ParticipantId) -> Result<Vec<Wish>, PortError>;
    async fn counts(&self) -> Result<HashMap<ParticipantId, usize>, PortError>;
    async fn insert(
        &self,
        p: ParticipantId,
        w: &ValidWish,
        image_url: Option<String>,
    ) -> Result<Wish, PortError>;
    async fn update(
        &self,
        id: &WishId,
        w: &ValidWish,
        image_url: Option<String>,
    ) -> Result<Wish, PortError>;
    async fn delete(&self, id: &WishId) -> Result<(), PortError>;
}

#[async_trait(?Send)]
pub trait ImageStorage {
    /// Uploads the image and returns its public URL.
    async fn upload(&self, img: ImageUpload) -> Result<String, PortError>;
    async fn delete(&self, url: &str) -> Result<(), PortError>;
}
