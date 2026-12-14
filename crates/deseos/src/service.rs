use std::collections::HashMap;
use std::rc::Rc;

use participantes::ParticipantId;
use thiserror::Error;

use crate::domain::{Wish, WishDraft, WishError};
use crate::ports::{ImageStorage, ImageUpload, PortError, WishRepository};

pub enum ImageChange {
    Keep,
    Replace(ImageUpload),
    Remove,
}

#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum ServiceError {
    #[error("{0}")]
    Invalid(WishError),
    #[error("No pudimos guardar. Revisa tu conexión e inténtalo otra vez.")]
    Unavailable(PortError),
}

impl From<WishError> for ServiceError {
    fn from(e: WishError) -> Self {
        ServiceError::Invalid(e)
    }
}

impl From<PortError> for ServiceError {
    fn from(e: PortError) -> Self {
        ServiceError::Unavailable(e)
    }
}

pub struct WishService {
    repo: Rc<dyn WishRepository>,
    images: Rc<dyn ImageStorage>,
}

impl WishService {
    pub fn new(repo: Rc<dyn WishRepository>, images: Rc<dyn ImageStorage>) -> Self {
        Self { repo, images }
    }

    pub async fn list(&self, p: ParticipantId) -> Result<Vec<Wish>, ServiceError> {
        Ok(self.repo.list_for(p).await?)
    }

    pub async fn counts(&self) -> Result<HashMap<ParticipantId, usize>, ServiceError> {
        Ok(self.repo.counts().await?)
    }

    pub async fn add(
        &self,
        p: &str,
        draft: &WishDraft,
        image: Option<ImageUpload>,
    ) -> Result<Wish, ServiceError> {
        let valid = draft.validate()?;
        let participant = participantes::find(p)
            .ok_or(WishError::UnknownParticipant)?
            .id;
        let image_url = match image {
            Some(img) => Some(self.images.upload(img).await?),
            None => None,
        };
        match self
            .repo
            .insert(participant, &valid, image_url.clone())
            .await
        {
            Ok(wish) => Ok(wish),
            Err(e) => {
                self.discard(image_url.as_deref()).await;
                Err(e.into())
            }
        }
    }

    pub async fn edit(
        &self,
        current: &Wish,
        draft: &WishDraft,
        change: ImageChange,
    ) -> Result<Wish, ServiceError> {
        let valid = draft.validate()?;
        let (new_url, uploaded) = match change {
            ImageChange::Keep => (current.image_url.clone(), None),
            ImageChange::Remove => (None, None),
            ImageChange::Replace(img) => {
                let url = self.images.upload(img).await?;
                (Some(url.clone()), Some(url))
            }
        };
        match self.repo.update(&current.id, &valid, new_url.clone()).await {
            Ok(wish) => {
                if new_url != current.image_url {
                    self.discard(current.image_url.as_deref()).await;
                }
                Ok(wish)
            }
            Err(e) => {
                self.discard(uploaded.as_deref()).await;
                Err(e.into())
            }
        }
    }

    pub async fn remove(&self, wish: &Wish) -> Result<(), ServiceError> {
        self.repo.delete(&wish.id).await?;
        self.discard(wish.image_url.as_deref()).await;
        Ok(())
    }

    /// Best-effort image cleanup: a failure here must not fail the operation.
    async fn discard(&self, url: Option<&str>) {
        if let Some(url) = url {
            let _ = self.images.delete(url).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::{InMemoryImageStorage, InMemoryWishRepository};
    use futures::executor::block_on;

    struct Fixture {
        repo: Rc<InMemoryWishRepository>,
        storage: Rc<InMemoryImageStorage>,
        service: WishService,
    }

    fn fixture() -> Fixture {
        let repo = Rc::new(InMemoryWishRepository::new());
        let storage = Rc::new(InMemoryImageStorage::new());
        let service = WishService::new(repo.clone(), storage.clone());
        Fixture {
            repo,
            storage,
            service,
        }
    }

    fn draft(title: &str) -> WishDraft {
        WishDraft {
            title: title.into(),
            ..Default::default()
        }
    }

    fn image() -> ImageUpload {
        ImageUpload {
            bytes: vec![1, 2, 3],
            content_type: "image/webp".into(),
        }
    }

    fn person() -> &'static str {
        participantes::DIRECTORY[0].id.as_str()
    }

    fn other_person() -> &'static str {
        participantes::DIRECTORY[1].id.as_str()
    }

    #[test]
    fn add_invalid_draft_uploads_nothing() {
        let f = fixture();
        let r = block_on(f.service.add(person(), &draft("   "), Some(image())));
        assert_eq!(
            r.unwrap_err(),
            ServiceError::Invalid(WishError::TitleRequired)
        );
        assert!(f.storage.stored().is_empty());
    }

    #[test]
    fn add_unknown_participant_is_rejected() {
        let f = fixture();
        let r = block_on(f.service.add("nadie", &draft("Libro"), Some(image())));
        assert_eq!(
            r.unwrap_err(),
            ServiceError::Invalid(WishError::UnknownParticipant)
        );
        assert!(f.storage.stored().is_empty());
    }

    #[test]
    fn add_with_image_stores_url_on_wish() {
        let f = fixture();
        let w = block_on(f.service.add(person(), &draft("Libro"), Some(image()))).unwrap();
        let stored = f.storage.stored();
        assert_eq!(stored.len(), 1);
        assert_eq!(w.image_url, Some(stored[0].clone()));
    }

    #[test]
    fn add_insert_failure_deletes_uploaded_image() {
        let f = fixture();
        // Upload succeeds (storage flag untouched); the repository fails.
        f.repo.fail_next(true);
        let r = block_on(f.service.add(person(), &draft("Libro"), Some(image())));
        assert!(matches!(r, Err(ServiceError::Unavailable(_))));
        assert!(f.storage.stored().is_empty());
        assert!(block_on(f.service.counts()).unwrap().is_empty());
    }

    #[test]
    fn edit_replace_deletes_old_image_after_update() {
        let f = fixture();
        let w = block_on(f.service.add(person(), &draft("Libro"), Some(image()))).unwrap();
        let old = w.image_url.clone().unwrap();
        let edited = block_on(
            f.service
                .edit(&w, &draft("Libro 2"), ImageChange::Replace(image())),
        )
        .unwrap();
        let new = edited.image_url.clone().unwrap();
        assert_ne!(old, new);
        assert_eq!(edited.title, "Libro 2");
        assert_eq!(f.storage.stored(), vec![new]);
    }

    #[test]
    fn edit_keep_preserves_image_url() {
        let f = fixture();
        let w = block_on(f.service.add(person(), &draft("Libro"), Some(image()))).unwrap();
        let edited = block_on(f.service.edit(&w, &draft("Otro"), ImageChange::Keep)).unwrap();
        assert_eq!(edited.image_url, w.image_url);
        assert_eq!(f.storage.stored().len(), 1);
    }

    #[test]
    fn remove_deletes_row_even_if_image_delete_fails() {
        let f = fixture();
        let w = block_on(f.service.add(person(), &draft("Libro"), Some(image()))).unwrap();
        f.storage.fail_next(true);
        block_on(f.service.remove(&w)).unwrap();
        let id = participantes::find(person()).unwrap().id;
        assert!(block_on(f.service.list(id)).unwrap().is_empty());
    }

    #[test]
    fn list_is_newest_first_and_counts_per_person() {
        let f = fixture();
        for t in ["Primero", "Segundo", "Tercero"] {
            block_on(f.service.add(person(), &draft(t), None)).unwrap();
        }
        block_on(f.service.add(other_person(), &draft("Otro"), None)).unwrap();
        let id = participantes::find(person()).unwrap().id;
        let titles: Vec<String> = block_on(f.service.list(id))
            .unwrap()
            .into_iter()
            .map(|w| w.title)
            .collect();
        assert_eq!(titles, ["Tercero", "Segundo", "Primero"]);
        let counts = block_on(f.service.counts()).unwrap();
        assert_eq!(counts[&id], 3);
        assert_eq!(counts[&participantes::find(other_person()).unwrap().id], 1);
    }
}
