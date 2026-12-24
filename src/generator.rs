use anyhow::{Context, Result};
use chrono::{Datelike, SecondsFormat, Utc};
use gray_matter::{engine::YAML, Matter};
use pulldown_cmark::{html, Options, Parser as MarkdownParser};
use regex::Regex;
use serde::Serialize;
use std::{
    collections::{BTreeSet, HashMap},
    fs,
    path::{Path, PathBuf},
};
use walkdir::{DirEntry, WalkDir};

use handlebars::{Handlebars, RenderError};

use crate::{
    concept::ConceptsContainer,
    config::SiteConfig,
    context::{ArchiveContext, LayoutContext, PageInfo, PostContext, TagContext},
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

        println!("Generating feed, sitemap and robots.txt");
        self.generate_feed(&posts)?;
        self.generate_sitemap(&posts)?;
        self.generate_robots()?;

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
            let page_title = capitalize(page);
            let page_info = PageInfo {
                title: format!("{} — {}", page_title, self.config.title),
                page_title,
                description: self.config.description.clone(),
                canonical_url: format!("{}/{}.html", self.site_base_url(), page),
                og_type: "website".to_string(),
                published_time: None,
            };
            let ctx = LayoutContext {
                body: rendered,
                inner_context: page_context,
                site: self.config.clone(),
                page: page_info,
                year: Utc::now().year(),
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
            excerpt: String::new(),      // Will be filled in process_posts
            reading_time: 0,             // Will be filled in process_posts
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

            let html_content = add_heading_anchors(&html_content);
            let html_content = wrap_tables(&html_content);
            post.excerpt = post
                .metadata
                .description
                .as_deref()
                .map(str::trim)
                .filter(|d| !d.is_empty())
                .map(ToOwned::to_owned)
                .unwrap_or_else(|| derive_excerpt(&html_content));
            post.reading_time = estimate_reading_time(&html_content);
            post.html_content = add_syntax_highlighting(&html_content);
        }
        Ok(posts)
    }

    fn generate_post_pages(&self, dirname: &str, posts: &[Post]) -> Result<()> {
        // Create posts directory
        let posts_path = self.output_dir.join(dirname);
        fs::create_dir_all(posts_path.clone())?;

        for (idx, post) in posts.iter().enumerate() {
            let template_name = post.metadata.template.as_deref().unwrap_or("post");
            let meta = post.to_min_meta();

            // Posts are sorted newest first.
            let prev_post = posts.get(idx + 1).map(Post::to_min_meta);
            let next_post = idx
                .checked_sub(1)
                .and_then(|i| posts.get(i))
                .map(Post::to_min_meta);

            let page = PageInfo {
                title: format!("{} — {}", meta.title, self.config.title),
                page_title: meta.title.clone(),
                description: meta.excerpt.clone(),
                canonical_url: format!(
                    "{}/posts/{}.html",
                    self.site_base_url(),
                    post.slug.trim_start_matches('/')
                ),
                og_type: "article".to_string(),
                published_time: Some(
                    post.metadata
                        .date
                        .to_rfc3339_opts(SecondsFormat::Secs, true),
                ),
            };

            let context = PostContext {
                site: self.config.clone(), // TODO: remove clone
                post: post.clone(),
                content: post.html_content.clone(),
                meta,
                prev_post,
                next_post,
            };

            let html = self.render_template(template_name, &context, page)?;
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
        let page = PageInfo {
            title: format!("Archive — {}", self.config.title),
            page_title: "Archive".to_string(),
            description: format!("All posts on {}.", self.config.title),
            canonical_url: format!("{}/archive.html", self.site_base_url()),
            og_type: "website".to_string(),
            published_time: None,
        };

        let html = self.render_template("archive", &context, page)?;
        fs::write(self.output_dir.join("archive.html"), html)?;
        Ok(())
    }

    fn generate_index_page(&self, posts: &[Post]) -> Result<()> {
        let context = ArchiveContext {
            site: self.config.clone(),
            posts_by_year: Post::group_by_year(posts),
        };
        let page = PageInfo {
            title: self.config.title.clone(),
            page_title: self.config.title.clone(),
            description: self.config.description.clone(),
            canonical_url: format!("{}/", self.site_base_url()),
            og_type: "website".to_string(),
            published_time: None,
        };

        let html = self.render_template("index", &context, page)?;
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
            let page = PageInfo {
                title: format!("Posts tagged with \"{}\" — {}", tag, self.config.title),
                page_title: format!("Posts tagged with \"{}\"", tag),
                description: format!("Posts tagged with \"{}\" on {}.", tag, self.config.title),
                canonical_url: format!("{}/tags/{}.html", self.site_base_url(), tag),
                og_type: "website".to_string(),
                published_time: None,
            };

            let html = self.render_template("tag", &context, page)?;
            fs::write(tags_dir.join(format!("{tag}.html")), html)?;
        }

        Ok(())
    }

    fn site_base_url(&self) -> String {
        self.config.url.trim_end_matches('/').to_string()
    }

    fn generate_feed(&self, posts: &[Post]) -> Result<()> {
        let base = self.site_base_url();
        let updated = posts
            .first()
            .map(|p| p.metadata.date)
            .unwrap_or_else(Utc::now)
            .to_rfc3339_opts(SecondsFormat::Secs, true);

        let mut entries = String::new();
        for post in posts {
            let link = format!("{}/posts/{}.html", base, post.slug.trim_start_matches('/'));
            let published = post
                .metadata
                .date
                .to_rfc3339_opts(SecondsFormat::Secs, true);
            let categories = post
                .metadata
                .tags
                .iter()
                .map(|tag| format!("    <category term=\"{}\"/>\n", xml_escape(tag)))
                .collect::<String>();
            entries.push_str(&format!(
                "  <entry>\n    <title>{}</title>\n    <link rel=\"alternate\" type=\"text/html\" href=\"{}\"/>\n    <id>{}</id>\n    <published>{}</published>\n    <updated>{}</updated>\n{}    <summary>{}</summary>\n    <content type=\"html\">{}</content>\n  </entry>\n",
                xml_escape(&post.metadata.title),
                xml_escape(&link),
                xml_escape(&link),
                published,
                published,
                categories,
                xml_escape(&post.excerpt),
                xml_escape(&post.html_content),
            ));
        }

        let feed = format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<feed xmlns=\"http://www.w3.org/2005/Atom\">\n  <title>{}</title>\n  <subtitle>{}</subtitle>\n  <link rel=\"self\" type=\"application/atom+xml\" href=\"{}/feed.xml\"/>\n  <link rel=\"alternate\" type=\"text/html\" href=\"{}/\"/>\n  <id>{}/</id>\n  <updated>{}</updated>\n  <author><name>{}</name></author>\n{}</feed>\n",
            xml_escape(&self.config.title),
            xml_escape(&self.config.description),
            xml_escape(&base),
            xml_escape(&base),
            xml_escape(&base),
            updated,
            xml_escape(&self.config.author),
            entries,
        );

        fs::write(self.output_dir.join("feed.xml"), feed)?;
        Ok(())
    }

    fn generate_sitemap(&self, posts: &[Post]) -> Result<()> {
        let base = self.site_base_url();
        let mut urls: Vec<(String, Option<String>)> = vec![
            (format!("{base}/"), None),
            (format!("{base}/archive.html"), None),
        ];

        for page in &self.config.other_pages {
            urls.push((format!("{base}/{page}.html"), None));
        }

        let mut tags = BTreeSet::new();
        for post in posts {
            urls.push((
                format!("{base}/posts/{}.html", post.slug.trim_start_matches('/')),
                Some(post.metadata.date.format("%Y-%m-%d").to_string()),
            ));
            for tag in &post.metadata.tags {
                tags.insert(tag.clone());
            }
        }
        for tag in tags {
            urls.push((format!("{base}/tags/{tag}.html"), None));
        }

        let mut xml = String::from(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
        );
        for (loc, lastmod) in urls {
            xml.push_str("  <url>\n");
            xml.push_str(&format!("    <loc>{}</loc>\n", xml_escape(&loc)));
            if let Some(lastmod) = lastmod {
                xml.push_str(&format!("    <lastmod>{lastmod}</lastmod>\n"));
            }
            xml.push_str("  </url>\n");
        }
        xml.push_str("</urlset>\n");

        fs::write(self.output_dir.join("sitemap.xml"), xml)?;
        Ok(())
    }

    fn generate_robots(&self) -> Result<()> {
        let robots = format!(
            "User-agent: *\nAllow: /\n\nSitemap: {}/sitemap.xml\n",
            self.site_base_url()
        );
        fs::write(self.output_dir.join("robots.txt"), robots)?;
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
        page: PageInfo,
    ) -> Result<String, RenderError> {
        let rendered = self.handlebars.render(template_name, context)?;
        let ctx = LayoutContext {
            body: rendered,
            inner_context: context,
            site: self.config.clone(),
            page,
            year: Utc::now().year(),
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

fn capitalize(value: &str) -> String {
    let mut chars = value.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

fn xml_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn decode_basic_entities(value: &str) -> String {
    value
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#x27;", "'")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
}

fn strip_tags(html: &str) -> String {
    let re = Regex::new(r"<[^>]+>").unwrap();
    decode_basic_entities(&re.replace_all(html, ""))
}

fn heading_slug(text: &str) -> String {
    let mut slug = String::new();
    let mut prev_dash = false;
    for ch in text.to_lowercase().chars() {
        if ch.is_alphanumeric() {
            slug.push(ch);
            prev_dash = false;
        } else if (ch.is_whitespace() || ch == '-' || ch == '_' || ch == '/')
            && !prev_dash
            && !slug.is_empty()
        {
            slug.push('-');
            prev_dash = true;
        }
    }
    let slug = slug.trim_matches('-');
    if slug.is_empty() {
        "section".to_string()
    } else {
        slug.to_string()
    }
}

fn add_heading_anchors(html: &str) -> String {
    let re = Regex::new(r"(?s)<(h[23])>(.*?)</h[23]>").unwrap();
    let mut result = String::new();
    let mut last_end = 0;
    let mut used: HashMap<String, usize> = HashMap::new();

    for caps in re.captures_iter(html) {
        let matched = caps.get(0).unwrap();
        result.push_str(&html[last_end..matched.start()]);

        let tag = &caps[1];
        let inner = &caps[2];
        let base_slug = heading_slug(&strip_tags(inner));
        let count = used.entry(base_slug.clone()).or_insert(0);
        *count += 1;
        let slug = if *count == 1 {
            base_slug
        } else {
            format!("{}-{}", base_slug, *count)
        };

        result.push_str(&format!(
            r##"<{tag} id="{slug}">{inner}<a class="heading-anchor" href="#{slug}" aria-label="Link to this section">#</a></{tag}>"##
        ));
        last_end = matched.end();
    }

    result.push_str(&html[last_end..]);
    result
}

fn wrap_tables(html: &str) -> String {
    let re = Regex::new(r"(?s)<table>(.*?)</table>").unwrap();
    re.replace_all(html, |caps: &regex::Captures| {
        format!(
            r#"<div class="table-wrap"><table>{}</table></div>"#,
            &caps[1]
        )
    })
    .to_string()
}

fn estimate_reading_time(html: &str) -> u32 {
    let pre_re = Regex::new(r"(?is)<pre.*?</pre>").unwrap();
    let text = strip_tags(&pre_re.replace_all(html, " "));
    let words = text
        .split_whitespace()
        .filter(|word| word.chars().any(|ch| ch.is_alphanumeric()))
        .count();
    std::cmp::max(1, (words as f64 / 200.0).ceil() as u32)
}

fn derive_excerpt(html: &str) -> String {
    let p_re = Regex::new(r"(?s)<p[^>]*>(.*?)</p>").unwrap();
    let raw = p_re
        .captures(html)
        .map(|caps| caps[1].to_string())
        .unwrap_or_else(|| html.to_string());
    let text = strip_tags(&raw)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");

    if text.chars().count() <= 180 {
        return text;
    }

    let mut excerpt: String = text.chars().take(180).collect();
    if let Some(pos) = excerpt.rfind(' ') {
        excerpt.truncate(pos);
    }
    excerpt.push('…');
    excerpt
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heading_anchors_are_added_with_unique_ids() {
        let html = "<h2>Hello World!</h2><h3>Hello World!</h3><h3>Don't panic</h3>";
        let result = add_heading_anchors(html);
        assert!(result.contains(r#"<h2 id="hello-world">"#));
        assert!(result.contains(r#"<h3 id="hello-world-2">"#));
        assert!(result.contains(r#"<h3 id="dont-panic">"#));
        assert!(result.contains(r##"href="#hello-world-2""##));
    }

    #[test]
    fn tables_are_wrapped_for_horizontal_scrolling() {
        let html = "<p>Before</p><table><tr><td>Cell</td></tr></table><p>After</p>";
        let result = wrap_tables(html);
        assert!(result
            .contains(r#"<div class="table-wrap"><table><tr><td>Cell</td></tr></table></div>"#));
    }

    #[test]
    fn excerpt_is_derived_from_first_paragraph() {
        let html = "<h2>Title</h2><p>Hello <strong>world</strong> &amp; friends.</p><p>Second.</p>";
        assert_eq!(derive_excerpt(html), "Hello world & friends.");
    }

    #[test]
    fn reading_time_ignores_code_blocks_and_rounds_up() {
        let words = "word ".repeat(401);
        let html = format!(
            "<p>{words}</p><pre><code>{}</code></pre>",
            "code ".repeat(1000)
        );
        assert_eq!(estimate_reading_time(&html), 3);
        assert_eq!(estimate_reading_time("<p>Short post.</p>"), 1);
    }

    #[test]
    fn xml_escaping_handles_special_characters() {
        assert_eq!(xml_escape("A & B < C"), "A &amp; B &lt; C");
    }
}
