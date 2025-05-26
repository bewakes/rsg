use anyhow::{Context, Result};
use gray_matter::{engine::YAML, Matter};
use pulldown_cmark::{html, Options, Parser as MarkdownParser};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};
use walkdir::WalkDir;

use handlebars::{Handlebars, RenderError};

use crate::{
    config::SiteConfig,
    post::{Post, PostMetadata},
};

pub struct SiteGenerator {
    pub config: SiteConfig,
    pub handlebars: Handlebars<'static>,
    pub source_dir: PathBuf,
    pub output_dir: PathBuf,
}

impl SiteGenerator {
    pub fn new(source_dir: PathBuf, output_dir: PathBuf) -> Result<Self> {
        let config_path = source_dir.join("config.yaml");
        let config = if config_path.exists() {
            let config_content =
                fs::read_to_string(&config_path).context("Failed to read config file")?;
            serde_yaml::from_str(&config_content).context("Failed to parse config file")?
        } else {
            SiteConfig::default()
        };

        let mut handlebars = Handlebars::new();

        // Register templates
        let template_dir = source_dir.join(&config.template_dir);
        if template_dir.exists() {
            for entry in WalkDir::new(&template_dir) {
                let entry = entry?;
                if entry.file_type().is_file() {
                    let path = entry.path();
                    if let Some(ext) = path.extension() {
                        if ext == "hbs" || ext == "handlebars" {
                            let template_name = path
                                .strip_prefix(&template_dir)?
                                .with_extension("")
                                .to_string_lossy()
                                .replace('\\', "/");

                            let template_content = fs::read_to_string(path)?;
                            handlebars
                                .register_template_string(&template_name, template_content)?;
                        }
                    }
                }
            }
        }

        Ok(Self {
            config,
            handlebars,
            source_dir,
            output_dir,
        })
    }

    pub fn build(&self) -> Result<()> {
        println!("Building site...");

        // Clean output directory
        if self.output_dir.exists() {
            fs::remove_dir_all(&self.output_dir)?;
        }
        fs::create_dir_all(&self.output_dir)?;

        // Process posts
        let posts = self.collect_posts()?;
        let posts = self.process_posts(posts)?;

        // Generate pages
        self.generate_post_pages(&posts)?;
        self.generate_index_page(&posts)?;
        self.generate_tag_pages(&posts)?;

        // Copy static files
        self.copy_static_files()?;

        println!("Site built successfully!");
        Ok(())
    }

    fn collect_posts(&self) -> Result<Vec<Post>> {
        let content_dir = self.source_dir.join(&self.config.content_dir);
        let mut posts = Vec::new();

        if !content_dir.exists() {
            return Ok(posts);
        }

        for entry in WalkDir::new(&content_dir) {
            let entry = entry?;
            if entry.file_type().is_file() {
                let path = entry.path();
                if let Some(ext) = path.extension() {
                    if ext == "md" || ext == "markdown" {
                        let post = self.parse_post(path)?;
                        if !post.metadata.draft {
                            posts.push(post);
                        }
                    }
                }
            }
        }

        // Sort posts by date (newest first)
        posts.sort_by(|a, b| b.metadata.date.cmp(&a.metadata.date));

        Ok(posts)
    }

    fn parse_post(&self, path: &Path) -> Result<Post> {
        let content = fs::read_to_string(path)?;
        let matter = Matter::<YAML>::new();
        let result = matter.parse(&content);

        let metadata: PostMetadata = if let Some(data) = result.data {
            data.deserialize()?
        } else {
            PostMetadata {
                title: path
                    .file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string(),
                date: None,
                tags: Vec::new(),
                template: None,
                draft: false,
            }
        };

        let relative_path = path.strip_prefix(&self.source_dir.join(&self.config.content_dir))?;
        let url = format!(
            "/{}",
            relative_path
                .with_extension("html")
                .to_string_lossy()
                .replace('\\', "/")
        );

        Ok(Post {
            metadata,
            content: result.content,
            path: path.to_path_buf(),
            url,
            html_content: String::new(), // Will be filled in process_posts
        })
    }

    fn process_posts(&self, mut posts: Vec<Post>) -> Result<Vec<Post>> {
        for post in &mut posts {
            // Convert markdown to HTML
            let mut options = Options::empty();
            options.insert(Options::ENABLE_STRIKETHROUGH);
            options.insert(Options::ENABLE_TABLES);
            options.insert(Options::ENABLE_FOOTNOTES);

            let parser = MarkdownParser::new_ext(&post.content, options);
            let mut html_content = String::new();
            html::push_html(&mut html_content, parser);

            post.html_content = html_content;
        }
        Ok(posts)
    }

    fn generate_post_pages(&self, posts: &[Post]) -> Result<()> {
        for post in posts {
            let template_name = post.metadata.template.as_deref().unwrap_or("post");

            let context = serde_json::json!({
                "site": self.config,
                "post": post,
                "content": post.html_content
            });

            let html = self.render_template(template_name, &context)?;
            let output_path = self.output_dir.join(post.url.trim_start_matches('/'));

            if let Some(parent) = output_path.parent() {
                fs::create_dir_all(parent)?;
            }

            fs::write(output_path, html)?;
        }
        Ok(())
    }

    fn generate_index_page(&self, posts: &[Post]) -> Result<()> {
        let context = serde_json::json!({
            "site": self.config,
            "posts": posts
        });

        let html = self.render_template("index", &context)?;
        fs::write(self.output_dir.join("index.html"), html)?;
        Ok(())
    }

    fn generate_tag_pages(&self, posts: &[Post]) -> Result<()> {
        let mut tags: HashMap<String, Vec<&Post>> = HashMap::new();

        for post in posts {
            for tag in &post.metadata.tags {
                tags.entry(tag.clone()).or_default().push(post);
            }
        }

        let tags_dir = self.output_dir.join("tags");
        if !tags.is_empty() {
            fs::create_dir_all(&tags_dir)?;
        }

        for (tag, tag_posts) in tags {
            let context = serde_json::json!({
                "site": self.config,
                "tag": tag,
                "posts": tag_posts
            });

            let html = self.render_template("tag", &context)?;
            fs::write(tags_dir.join(format!("{}.html", tag)), html)?;
        }

        Ok(())
    }

    fn copy_static_files(&self) -> Result<()> {
        let static_dir = self.source_dir.join("static");
        if !static_dir.exists() {
            return Ok(());
        }

        for entry in WalkDir::new(&static_dir) {
            let entry = entry?;
            if entry.file_type().is_file() {
                let src_path = entry.path();
                let rel_path = src_path.strip_prefix(&static_dir)?;
                let dest_path = self.output_dir.join(rel_path);

                if let Some(parent) = dest_path.parent() {
                    fs::create_dir_all(parent)?;
                }

                fs::copy(src_path, dest_path)?;
            }
        }
        Ok(())
    }

    fn render_template(
        &self,
        template_name: &str,
        context: &serde_json::Value,
    ) -> Result<String, RenderError> {
        self.handlebars.render(template_name, context)
    }
}
