use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SiteConfig {
    pub title: String,
    pub description: String,
    pub url: String,
    pub author: String,
    #[serde(default)]
    pub template_dir: String,
    #[serde(default)]
    pub content_dir: String,
    /// Output directory, relative to the source directory unless absolute.
    #[serde(default = "default_output_dir")]
    pub output_dir: String,
    /// Any other non-archival pages like about, contact, etc. without extension.
    pub other_pages: Vec<String>,
    /// Other raw pages path with just html(non-templated), will be copied to output directory
    pub raw_pages: Vec<String>,
    /// Optional Waline server URL for post comments. Comments are hidden when empty.
    #[serde(default)]
    pub waline_server_url: String,
}

impl Default for SiteConfig {
    fn default() -> Self {
        Self {
            title: "My Site".to_string(),
            description: "A static site".to_string(),
            url: "https://example.com".to_string(),
            author: "Author".to_string(),
            template_dir: "templates".to_string(),
            content_dir: "content".to_string(),
            output_dir: default_output_dir(),
            other_pages: Vec::new(),
            raw_pages: Vec::new(),
            waline_server_url: String::new(),
        }
    }
}

fn default_output_dir() -> String {
    "_site".to_string()
}
