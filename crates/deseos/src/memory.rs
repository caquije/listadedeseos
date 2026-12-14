//! In-memory adapters for tests and demos.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use async_trait::async_trait;
use participantes::ParticipantId;

use crate::domain::{ValidWish, Wish, WishId};
use crate::ports::{ImageStorage, ImageUpload, PortError, WishRepository};

fn take_failure(flag: &Cell<bool>) -> Result<(), PortError> {
    if flag.replace(false) {
        Err(PortError("simulated failure".into()))
    } else {
        Ok(())
    }
}

#[derive(Default)]
pub struct InMemoryWishRepository {
    wishes: RefCell<Vec<Wish>>,
    counter: Cell<u64>,
    fail: Cell<bool>,
}

impl InMemoryWishRepository {
    pub fn new() -> Self {
        Self::default()
    }

    /// Makes the next call (any method) fail once.
    pub fn fail_next(&self, fail: bool) {
        self.fail.set(fail);
    }
}

#[async_trait(?Send)]
impl WishRepository for InMemoryWishRepository {
    async fn list_for(&self, p: ParticipantId) -> Result<Vec<Wish>, PortError> {
        take_failure(&self.fail)?;
        let mut list: Vec<Wish> = self
            .wishes
            .borrow()
            .iter()
            .filter(|w| w.participant == p)
            .cloned()
            .collect();
        list.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        Ok(list)
    }

    async fn counts(&self) -> Result<HashMap<ParticipantId, usize>, PortError> {
        take_failure(&self.fail)?;
        let mut counts = HashMap::new();
        for w in self.wishes.borrow().iter() {
            *counts.entry(w.participant).or_insert(0) += 1;
        }
        Ok(counts)
    }

    async fn insert(
        &self,
        p: ParticipantId,
        w: &ValidWish,
        image_url: Option<String>,
    ) -> Result<Wish, PortError> {
        take_failure(&self.fail)?;
        let n = self.counter.get() + 1;
        self.counter.set(n);
        let wish = Wish {
            id: WishId(format!("wish-{n}")),
            participant: p,
            title: w.title.clone(),
            description: w.description.clone(),
            link: w.link.clone(),
            image_url,
            created_at: format!("{n:020}"),
        };
        self.wishes.borrow_mut().push(wish.clone());
        Ok(wish)
    }

    async fn update(
        &self,
        id: &WishId,
        w: &ValidWish,
        image_url: Option<String>,
    ) -> Result<Wish, PortError> {
        take_failure(&self.fail)?;
        let mut wishes = self.wishes.borrow_mut();
        let wish = wishes
            .iter_mut()
            .find(|x| &x.id == id)
            .ok_or_else(|| PortError(format!("wish not found: {}", id.0)))?;
        wish.title = w.title.clone();
        wish.description = w.description.clone();
        wish.link = w.link.clone();
        wish.image_url = image_url;
        Ok(wish.clone())
    }

    async fn delete(&self, id: &WishId) -> Result<(), PortError> {
        take_failure(&self.fail)?;
        self.wishes.borrow_mut().retain(|w| &w.id != id);
        Ok(())
    }
}

#[derive(Default)]
pub struct InMemoryImageStorage {
    urls: RefCell<Vec<String>>,
    counter: Cell<u64>,
    fail: Cell<bool>,
}

impl InMemoryImageStorage {
    pub fn new() -> Self {
        Self::default()
    }

    /// Makes the next call (upload or delete) fail once.
    pub fn fail_next(&self, fail: bool) {
        self.fail.set(fail);
    }

    /// Public URLs currently stored.
    pub fn stored(&self) -> Vec<String> {
        self.urls.borrow().clone()
    }
}

#[async_trait(?Send)]
impl ImageStorage for InMemoryImageStorage {
    async fn upload(&self, img: ImageUpload) -> Result<String, PortError> {
        take_failure(&self.fail)?;
        let n = self.counter.get() + 1;
        self.counter.set(n);
        let ext = if img.content_type == "image/webp" {
            "webp"
        } else {
            "jpg"
        };
        let url = format!("memory://imagenes/{n}.{ext}");
        self.urls.borrow_mut().push(url.clone());
        Ok(url)
    }

    async fn delete(&self, url: &str) -> Result<(), PortError> {
        take_failure(&self.fail)?;
        self.urls.borrow_mut().retain(|u| u != url);
        Ok(())
    }
}
