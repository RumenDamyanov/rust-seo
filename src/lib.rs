#![deny(missing_docs)]

//! Deterministic SEO tags, JSON-LD, and a page score.
//!
//! `rumenx-seo` writes values you already have. It does not call an AI
//! provider, fetch a page, or depend on a web framework.

mod error;
mod meta;
mod schema;
mod score;

pub use chrono::{DateTime, Utc};
pub use error::Error;
pub use meta::{Document, Robots, TwitterCard};
pub use schema::{Breadcrumb, Organization, Product};
pub use score::{Score, score_document, score_html};

#[cfg(test)]
mod tests;
