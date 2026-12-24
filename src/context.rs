use serde::Serialize;

use crate::{
    config::SiteConfig,
    post::{Post, PostMetaMin, YearGroup},
};

#[derive(Debug, Clone, Serialize)]
pub struct TagContext {
    pub site: SiteConfig,
    pub tag: String,
    pub posts: Vec<Post>,
    pub posts_count: usize,
    pub posts_by_year: Vec<YearGroup>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ArchiveContext {
    pub site: SiteConfig,
    pub posts_by_year: Vec<YearGroup>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PostContext {
    pub site: SiteConfig,
    pub post: Post,
    pub meta: PostMetaMin,
    pub content: String,
    pub prev_post: Option<PostMetaMin>,
    pub next_post: Option<PostMetaMin>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PageInfo {
    pub title: String,
    pub page_title: String,
    pub description: String,
    pub canonical_url: String,
    pub og_type: String,
    pub published_time: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LayoutContext<T: Serialize> {
    pub body: String,
    pub inner_context: T,
    pub site: SiteConfig,
    pub page: PageInfo,
    pub year: i32,
}
