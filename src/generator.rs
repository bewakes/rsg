use anyhow::{Context, Result};
use chrono::Datelike;
use gray_matter::{engine::YAML, Matter};
use pulldown_cmark::{html, Options, Parser as MarkdownParser};
use serde::Serialize;
use std::{
    collections::{BTreeMap, HashMap},
    fs,
    path::{Path, PathBuf},
};
use walkdir::{DirEntry, WalkDir};

use handlebars::{Handlebars, RenderError};

use crate::{
    config::SiteConfig,
    context::{IndexContext, LayoutContext, PostContext, TagContext},
    post::{Post, PostMetaMin, PostMetadata, YearGroup},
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
                println!("entry: {:?}", entry);
                if is_file_with_ext(&entry, &["hbs", "handlebars"])? {
                    let path = entry.path();
                    let template_name = path
                        .strip_prefix(&template_dir)?
                        .with_extension("")
                        .to_string_lossy()
                        .replace('\\', "/");

                    let template_content = fs::read_to_string(path)?;
                    handlebars.register_template_string(&template_name, template_content)?;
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
        println!("Collecting posts");
        let posts = self.collect_posts()?;
        let posts = self.process_posts(posts)?;

        // Generate pages
        println!("Generating post pages");
        self.generate_post_pages(&posts)?;
        println!("Generating index page");
        self.generate_index_page(&posts)?;
        // println!("Generating tag pages");
        // self.generate_tag_pages(&posts)?;

        println!("Copying static files");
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
            if is_file_with_ext(&entry, &["md", "markdown"])? {
                let path = entry.path();
                println!("Parsing post {:?}", path);
                let post = self.parse_post(path)?;
                if !post.metadata.draft {
                    posts.push(post);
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
            // TODO: post process date
            data.deserialize()?
        } else {
            anyhow::bail!("Could not parse matter from {:?}", path);
        };

        let relative_path = path.strip_prefix(self.source_dir.join(&self.config.content_dir))?;
        let slug = relative_path
            .to_string_lossy()
            .replace(".md", "")
            .replace([' ', '/', '\\'], "-"); // TODO: other patterns, or url escape entirely

        Ok(Post {
            metadata,
            content: result.content,
            path: path.to_path_buf(),
            slug,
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

            post.html_content = add_syntax_highlighting(&html_content);
        }
        Ok(posts)
    }

    fn generate_post_pages(&self, posts: &[Post]) -> Result<()> {
        // Create posts directory
        let posts_path = self.output_dir.join("posts");
        fs::create_dir_all(posts_path.clone())?;

        for post in posts {
            let template_name = post.metadata.template.as_deref().unwrap_or("post");

            let context = PostContext {
                site: self.config.clone(), // TODO: remove clone
                post: post.clone(),
                content: post.html_content.clone(),
                meta: post.to_min_meta(),
            };

            let html = self.render_template(template_name, &context)?;
            let fname = format!("{}.html", post.slug.trim_start_matches('/'));
            let output_path = posts_path.join(fname);

            if let Some(parent) = output_path.parent() {
                fs::create_dir_all(parent)?;
            }

            println!("Writing to {:?}", output_path);
            fs::write(output_path, html)?;
        }
        Ok(())
    }

    fn generate_index_page(&self, posts: &[Post]) -> Result<()> {
        let mut posts_by_year: BTreeMap<i32, Vec<PostMetaMin>> = BTreeMap::new();

        for p in posts {
            let year = p.metadata.date.year();
            posts_by_year.entry(year).or_default().push(p.to_min_meta());
        }
        let posts_by_year: Vec<_> = posts_by_year
            .into_iter()
            .rev() // Most recent first
            .map(|(year, mut posts)| {
                // Sort posts within year by date descending (most recent first)
                posts.sort_by(|a, b| b.date.cmp(&a.date));
                YearGroup { year, posts }
            })
            .collect();

        let context = IndexContext {
            site: self.config.clone(),
            posts_by_year,
        };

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
            let context = TagContext {
                site: self.config.clone(),
                tag: tag.clone(),
                posts: tag_posts.iter().map(|x| (**x).clone()).collect(),
                posts_count: tag_posts.len(),
            };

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

    fn render_template<T: Serialize>(
        &self,
        template_name: &str,
        context: &T,
    ) -> Result<String, RenderError> {
        let rendered = self.handlebars.render(template_name, context)?;
        let ctx = LayoutContext { body: rendered };
        self.handlebars.render("layout", &ctx)
    }
}

fn is_file_with_ext(entry: &DirEntry, exts: &[&str]) -> Result<bool> {
    if entry.file_type().is_file() {
        let path = entry.path();
        if let Some(ext) = path.extension().and_then(|x| x.to_str()) {
            if exts.contains(&ext) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn add_syntax_highlighting(html: &str) -> String {
    // Simple approach: just add Prism classes to code blocks
    let re = regex::Regex::new(r#"<code class="language-(\w+)">(.*?)</code>"#).unwrap();

    re.replace_all(html, |caps: &regex::Captures| {
        let lang = &caps[1];
        let code = &caps[2];
        format!(r#"<code class="language-{lang}">{code}</code>"#)
    })
    .to_string()
}
