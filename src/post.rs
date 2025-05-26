use std::path::PathBuf;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostMetadata {
    pub title: String,
    #[serde(default)]
    pub date: DateTime<Utc>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub template: Option<String>,
    #[serde(default)]
    pub draft: bool,
}

impl PostMetadata {}

/// Minimal post metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostMetaMin {
    pub slug: String,
    pub title: String,
    pub date: DateTime<Utc>,
    pub formatted_date: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Post {
    pub slug: String,
    pub metadata: PostMetadata,
    pub content: String,
    pub path: PathBuf,
    pub html_content: String,
}

impl Post {
    pub fn to_min_meta(&self) -> PostMetaMin {
        PostMetaMin {
            title: self.metadata.title.clone(),
            slug: self.slug.clone(),
            date: self.metadata.date,
            formatted_date: self.metadata.date.format("%b %d").to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct YearGroup {
    pub year: i32,
    pub posts: Vec<PostMetaMin>,
}
