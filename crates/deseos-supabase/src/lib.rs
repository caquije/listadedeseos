//! Supabase adapter (PostgREST + Storage) for the `deseos` ports.

pub mod config;
pub mod endpoints;
#[cfg(target_arch = "wasm32")]
pub mod http;
pub mod rows;

pub use config::SupabaseConfig;
#[cfg(target_arch = "wasm32")]
pub use http::{SupabaseImageStorage, SupabaseWishRepository};
