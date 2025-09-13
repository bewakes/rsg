use anyhow::{Context, Result};
use gray_matter::{engine::YAML, Matter};
use pulldown_cmark::{html, Options, Parser as MarkdownParser};
use serde::Serialize;
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};
use walkdir::{DirEntry, WalkDir};

use handlebars::{Handlebars, RenderError};

use crate::{
    concept::ConceptsContainer,
    config::SiteConfig,
    context::{ArchiveContext, LayoutContext, PostContext, TagContext},
    post::{Post, PostMetadata},
    utils::slugify,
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
                if is_file_with_ext(&entry, &["hbs", "handlebars"])? {
                    let path = entry.path();
                    let template_name = path
                        .strip_prefix(&template_dir)?
                        .with_extension("")
                        .to_string_lossy()
                        .replace('\\', "/");

                    let template_content = fs::read_to_string(path)?;
                    println!("Registering {template_name}");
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

    fn posts_dir(&self) -> PathBuf {
        self.source_dir.join(&self.config.content_dir).join("posts")
    }

    fn concepts_dir(&self) -> PathBuf {
        self.source_dir
            .join(&self.config.content_dir)
            .join("concepts")
    }

    pub fn build(&self) -> Result<()> {
        println!("Building site...");

        // Create output dir if not exists
        fs::create_dir_all(&self.output_dir)?;

        // Process posts
        println!("Collecting posts");
        let posts = self.collect_posts()?;
        let posts = self.process_posts(posts)?;

        // Process concepts
        println!("Collecting concepts");
        let concepts = self.collect_concepts()?;

        // Generage concepts pages
        // TODO: concepts index
        println!("Generating concepts");
        self.generate_concepts_index(&concepts)?;
        self.generate_concepts_pages(&concepts)?;

        self.generate_index_page(&posts)?;

        // build major posts and related pages
        self.build_posts_and_related_pages(&posts)?;

        // build other custom posts
        self.build_custom_pages()?;

        // include raw pages
        self.include_raw_pages()?;

        println!("Copying static files");
        // Copy static files
        self.copy_static_files()?;

        println!("Site built successfully!");
        Ok(())
    }

    fn build_custom_pages(&self) -> Result<()> {
        let pages_path = self.source_dir.join(&self.config.content_dir);

        let mut new_handlebars = Handlebars::new();

        let page_context = (); // todo:

        for page in self.config.other_pages.iter() {
            let page_path = pages_path.join(format!("{page}.hbs"));
            println!("Page path {page_path:?}");
            let content = fs::read_to_string(page_path)?;

            new_handlebars.register_template_string(page, content)?;
        }

        for page in self.config.other_pages.iter() {
            let rendered = new_handlebars.render(page, &page_context)?;
            let ctx = LayoutContext {
                body: rendered,
                inner_context: page_context,
            };
            let rendered_content = self.handlebars.render("layout", &ctx)?;

            let fname = format!("{page}.html");
            let out = self.output_dir.join(fname);
            fs::write(out, rendered_content)?;
        }
        Ok(())
    }

    fn include_raw_pages(&self) -> Result<()> {
        let len = self.config.raw_pages.len();
        println!("Copying {len} raw pages");
        for path in &self.config.raw_pages {
            let path_obj = Path::new(&path);
            if path_obj.is_file() {
                let html = fs::read_to_string(path)?;
                let fname = path_obj.file_name().unwrap();
                let out = self.output_dir.join(fname);
                println!("Copying {path:?} to {out:?}.");
                fs::write(out, html)?;
            }
        }
        println!("Copied {len} raw pages");
        Ok(())
    }
    fn build_posts_and_related_pages(&self, posts: &[Post]) -> Result<()> {
        let dirnames = ["posts", "tags"];

        for dirname in dirnames {
            let path = self.output_dir.join(dirname);
            // Clean and recreate directory
            if path.exists() {
                fs::remove_dir_all(&path)?;
            }

            fs::create_dir_all(path)?;
        }

        // Generate pages
        println!("Generating post pages");
        self.generate_post_pages("posts", posts)?;

        println!("Generating index page");
        self.generate_archive_page(posts)?;

        println!("Generating tag pages");
        self.generate_tag_pages("tags", posts)?;
        println!("Generated tag pages");
        Ok(())
    }

    fn collect_posts(&self) -> Result<Vec<Post>> {
        let posts_dir = self.posts_dir();
        let mut posts = Vec::new();

        if !posts_dir.exists() {
            return Ok(posts);
        }

        for entry in WalkDir::new(&posts_dir) {
            let entry = entry?;
            if is_file_with_ext(&entry, &["md", "markdown"])? {
                let path = entry.path();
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

    fn collect_concepts(&self) -> Result<Vec<ConceptsContainer>> {
        let concepts_dir = self.concepts_dir();
        let mut concepts = Vec::new();

        if !concepts_dir.exists() {
            return Ok(concepts);
        }

        for entry in WalkDir::new(&concepts_dir) {
            let entry = entry?;
            if is_file_with_ext(&entry, &["json"])? {
                let path = entry.path();
                let concept_raw = fs::read_to_string(path)?;
                let relative_path = path.strip_prefix(self.concepts_dir())?.with_extension("");
                let slug = slugify(&relative_path.to_string_lossy());
                let concept: ConceptsContainer = serde_json::from_str(&concept_raw)
                    .context("concept is not a valid json file")?;
                concepts.push(concept.with_length().with_slug(slug));
            }
        }

        // Sort posts lexicographically
        concepts.sort_by(|a, b| b.title.cmp(&a.title));

        Ok(concepts)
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

        let relative_path = path.strip_prefix(self.posts_dir())?.with_extension("");
        let slug = slugify(&relative_path.to_string_lossy());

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

    fn generate_post_pages(&self, dirname: &str, posts: &[Post]) -> Result<()> {
        // Create posts directory
        let posts_path = self.output_dir.join(dirname);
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

            println!("Writing to {output_path:?}");
            fs::write(output_path, html)?;
        }
        Ok(())
    }

    fn generate_concepts_pages(&self, concepts: &[ConceptsContainer]) -> Result<()> {
        // Create posts directory
        let concepts_path = self.output_dir.join("concepts");
        fs::create_dir_all(concepts_path.clone())?;

        for concept in concepts {
            let template_name = "concept";

            let html = self.handlebars.render(template_name, &concept)?;
            let fname = format!("{}.html", concept.slug.trim_start_matches('/'));
            let output_path = concepts_path.join(fname);

            if let Some(parent) = output_path.parent() {
                fs::create_dir_all(parent)?;
            }

            println!("Writing to {output_path:?}");
            fs::write(output_path, html)?;
        }
        Ok(())
    }

    fn generate_concepts_index(&self, concepts: &[ConceptsContainer]) -> Result<()> {
        // Create posts directory
        let concepts_path = self.output_dir.join("concepts");
        fs::create_dir_all(concepts_path.clone())?;

        // sort concepts
        let mut concepts = concepts.to_vec();
        concepts.sort_by(|a, b| a.title.cmp(&b.title));

        let html = self.handlebars.render("concepts_index", &concepts)?;
        let output_path = concepts_path.join("index.html");
        fs::write(output_path, html)?;

        Ok(())
    }

    fn generate_archive_page(&self, posts: &[Post]) -> Result<()> {
        let context = ArchiveContext {
            site: self.config.clone(),
            posts_by_year: Post::group_by_year(posts),
        };

        let html = self.render_template("archive", &context)?;
        fs::write(self.output_dir.join("archive.html"), html)?;
        Ok(())
    }

    fn generate_index_page(&self, posts: &[Post]) -> Result<()> {
        let context = ArchiveContext {
            site: self.config.clone(),
            posts_by_year: Post::group_by_year(posts),
        };

        let html = self.render_template("index", &context)?;
        fs::write(self.output_dir.join("index.html"), html)?;
        Ok(())
    }

    fn generate_tag_pages(&self, dirname: &str, posts: &[Post]) -> Result<()> {
        let mut tags: HashMap<String, Vec<Post>> = HashMap::new();

        for post in posts {
            for tag in &post.metadata.tags {
                tags.entry(tag.clone()).or_default().push(post.clone());
            }
        }

        let tags_dir = self.output_dir.join(dirname);
        if !tags.is_empty() {
            fs::create_dir_all(&tags_dir)?;
        }

        for (tag, tag_posts) in tags {
            let context = TagContext {
                site: self.config.clone(),
                tag: tag.clone(),
                posts: tag_posts.iter().map(|x| (*x).clone()).collect(),
                posts_count: tag_posts.len(),
                posts_by_year: Post::group_by_year(&tag_posts),
            };

            let html = self.render_template("tag", &context)?;
            fs::write(tags_dir.join(format!("{tag}.html")), html)?;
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
        let ctx = LayoutContext {
            body: rendered,
            inner_context: context,
        };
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
