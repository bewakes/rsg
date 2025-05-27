use anyhow::Result;
use std::fs;
use std::path::Path;

use rsg::config::SiteConfig;

pub fn init_site(path: &Path) -> Result<()> {
    println!("Initializing new site at {:?}", path);

    fs::create_dir_all(path)?;
    fs::create_dir_all(path.join("content"))?;
    fs::create_dir_all(path.join("templates"))?;
    fs::create_dir_all(path.join("static"))?;

    // Create config file
    let config = SiteConfig::default();
    let config_yaml = serde_yaml::to_string(&config)?;
    fs::write(path.join("config.yaml"), config_yaml)?;

    // Create default templates
    let post_template = r#"<article class="post">
    <header class="post-header">
        <h1 class="post-title">{{post.metadata.title}}</h1>
        
        <div class="post-meta">
            {{#if post.metadata.date}}
            <time class="post-date" datetime="{{post.metadata.date}}">
                {{post.metadata.date}}
            </time>
            {{/if}}
            
            {{#if post.metadata.tags}}
            <div class="post-tags">
                {{#each post.metadata.tags}}
                <a href="/tags/{{this}}.html" class="tag">#{{this}}</a>
                {{/each}}
            </div>
            {{/if}}
        </div>
    </header>
    
    <div class="post-content">
        {{{post.html_content}}}
    </div>
    
    <footer class="post-footer">
        <p><a href="/" class="back-link">← Back to all posts</a></p>
    </footer>
</article>

<style>
    .post {
        background: white;
        border-radius: var(--radius-lg);
        box-shadow: var(--shadow-sm);
        border: 1px solid var(--color-border);
        overflow: hidden;
    }
    
    @media (prefers-color-scheme: dark) {
        .post {
            background: var(--color-bg-secondary);
        }
    }
    
    .post-header {
        padding: 2rem 2rem 1rem;
        border-bottom: 1px solid var(--color-border-light);
    }
    
    .post-title {
        margin-bottom: 1rem;
        font-size: 2.25rem;
        font-weight: 700;
        line-height: 1.2;
    }
    
    .post-meta {
        display: flex;
        flex-wrap: wrap;
        gap: 1rem;
        align-items: center;
        color: var(--color-text-light);
        font-size: 0.875rem;
    }
    
    .post-date {
        font-weight: 500;
    }
    
    .post-tags {
        display: flex;
        gap: 0.5rem;
        flex-wrap: wrap;
    }
    
    .tag {
        background: var(--color-primary);
        color: white;
        padding: 0.25rem 0.5rem;
        border-radius: 9999px;
        font-size: 0.75rem;
        font-weight: 500;
        text-decoration: none;
        transition: all 0.2s ease;
    }
    
    .tag:hover {
        background: var(--color-primary-dark);
        transform: translateY(-1px);
        color: white;
        text-decoration: none;
    }
    
    .post-content {
        padding: 2rem;
        line-height: 1.7;
    }
    
    .post-content h2 {
        margin-top: 2rem;
        margin-bottom: 1rem;
        font-size: 1.5rem;
    }
    
    .post-content h3 {
        margin-top: 1.5rem;
        margin-bottom: 0.75rem;
        font-size: 1.25rem;
    }
    
    .post-footer {
        padding: 1rem 2rem 2rem;
        border-top: 1px solid var(--color-border-light);
    }
    
    .back-link {
        color: var(--color-text-light);
        font-weight: 500;
        transition: color 0.2s ease;
    }
    
    .back-link:hover {
        color: var(--color-primary);
    }
</style>"#;

    let tag_template = r#"<div class="tag-page">
    <header class="tag-header">
        <h1 class="tag-title">Posts tagged with "<span class="tag-name">{{tag}}</span>"</h1>
        <p class="tag-count">{{posts_count}} post{{#unless (eq posts_count 1)}}s{{/unless}} found</p>
    </header>
    
    <div class="posts-grid">
        {{#each posts}}
        <article class="post-card">
            <div class="post-card-content">
                <h2 class="post-card-title">
                    <a href="{{url}}">{{metadata.title}}</a>
                </h2>
                
                <div class="post-card-meta">
                    {{#if metadata.date}}
                    <time class="post-card-date" datetime="{{metadata.date}}">
                        {{metadata.date}}
                    </time>
                    {{/if}}
                    
                    {{#if metadata.tags}}
                    <div class="post-card-tags">
                        {{#each metadata.tags}}
                        <a href="/tags/{{this}}.html" class="tag-small">#{{this}}</a>
                        {{/each}}
                    </div>
                    {{/if}}
                </div>
            </div>
        </article>
        {{/each}}
    </div>
    
    <div class="tag-navigation">
        <a href="/" class="back-link">← Back to all posts</a>
    </div>
</div>

<style>
    .tag-header {
        text-align: center;
        margin-bottom: 2rem;
        padding: 2rem 0;
        background: linear-gradient(135deg, var(--color-bg-secondary), var(--color-bg));
        border-radius: var(--radius-lg);
        border: 1px solid var(--color-border);
    }
    
    .tag-title {
        font-size: 2rem;
        font-weight: 700;
        margin-bottom: 0.5rem;
    }
    
    .tag-name {
        color: var(--color-primary);
        background: var(--color-primary);
        color: white;
        padding: 0.25rem 0.5rem;
        border-radius: 0.25rem;
        font-weight: 600;
    }
    
    .tag-count {
        color: var(--color-text-light);
        font-size: 1rem;
        margin: 0;
    }
    
    .tag-navigation {
        text-align: center;
        margin-top: 3rem;
        padding-top: 2rem;
        border-top: 1px solid var(--color-border);
    }
    
    .back-link {
        color: var(--color-text-light);
        font-weight: 500;
        transition: color 0.2s ease;
        display: inline-flex;
        align-items: center;
        gap: 0.5rem;
    }
    
    .back-link:hover {
        color: var(--color-primary);
    }
</style>"#;

    fs::write(path.join("templates/post.hbs"), POST_TEMPLATE)?;
    fs::write(path.join("templates/index.hbs"), INDEX_TEMPLATE)?;
    fs::write(path.join("templates/tag.hbs"), tag_template)?;

    // Create sample post
    let sample_post = r#"---
title: "Hello World"
date: 2024-01-01T00:00:00Z
tags: ["welcome", "first-post"]
template: "post"
---

# Welcome to your new site!

This is your first post. You can edit this file or create new ones in the `content` directory.

## Features

- Markdown support
- Template system with Handlebars
- Tag-based organization
- Static file copying
- Watch mode for development

Happy blogging!"#;

    fs::write(path.join("content/hello-world.md"), sample_post)?;

    // Create sample CSS file
    let sample_css = r#"/* Additional custom styles for your site */

/* Custom animations */
@keyframes fadeInUp {
    from {
        opacity: 0;
        transform: translateY(20px);
    }
    to {
        opacity: 1;
        transform: translateY(0);
    }
}

.post-card {
    animation: fadeInUp 0.6s ease-out;
}

.post-card:nth-child(even) {
    animation-delay: 0.1s;
}

.post-card:nth-child(odd) {
    animation-delay: 0.2s;
}

/* Custom code syntax highlighting */
pre code {
    font-size: 0.875rem;
    line-height: 1.5;
}

/* Custom blockquote styles */
blockquote {
    position: relative;
    font-size: 1.125rem;
    padding: 1.5rem;
    margin: 2rem 0;
    background: var(--color-bg-secondary);
    border-radius: var(--radius);
    border-left: 4px solid var(--color-primary);
}

blockquote::before {
    content: '"';
    font-size: 4rem;
    color: var(--color-primary);
    position: absolute;
    top: -0.5rem;
    left: 0.5rem;
    opacity: 0.3;
    font-family: Georgia, serif;
}

/* Responsive improvements */
@media (max-width: 640px) {
    .container {
        padding: 0 0.75rem;
    }
    
    header {
        padding: 2rem 0;
    }
    
    header h1 {
        font-size: 2rem;
    }
    
    .post-header,
    .post-content,
    .post-footer {
        padding-left: 1rem;
        padding-right: 1rem;
    }
    
    .post-title {
        font-size: 1.75rem;
    }
}"#;

    fs::write(path.join("static/style.css"), sample_css)?;

    println!("Site initialized! Edit the files and run 'rsg build' to generate your site.");
    Ok(())
}

const INDEX_TEMPLATE: &str = r#"
<!DOCTYPE html>
<html lang="en" class="scroll-smooth">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>Clean Blog</title>

  <script src="https://cdn.tailwindcss.com"></script>
  <script>
    tailwind = {
      config: {
        darkMode: 'class'
      }
    };
  </script>
</head>

<body class="font-serif bg-white text-gray-900 dark:bg-gray-900 dark:text-gray-100 transition-colors duration-300">

  <!-- Header -->
  <header class="border-b border-gray-200 dark:border-gray-700">
    <div class="max-w-3xl mx-auto px-4 py-6 flex justify-between items-center">
      <h1 class="text-2xl font-semibold">Blog Archive</h1>
      <!-- Toggle Switch -->
      <label class="relative inline-flex items-center cursor-pointer">
        <input type="checkbox" id="darkModeToggle" class="sr-only peer" checked>
        <div class="w-11 h-6 bg-gray-300 rounded-full peer dark:bg-gray-700 peer-focus:ring-2 peer-focus:ring-blue-500 transition-all duration-300"></div>
        <div class="absolute left-0.5 top-0.5 bg-white dark:bg-gray-100 w-5 h-5 rounded-full transition-transform duration-300 peer-checked:translate-x-full"></div>
      </label>
    </div>
  </header>

  <!-- Archive Listing -->
  <main class="max-w-3xl mx-auto px-4 py-10 space-y-10">
    <!-- Year Group -->
    {{#each posts_by_year}}
    <section>
      <h2 class="text-xl font-bold border-b pb-1 border-gray-300 dark:border-gray-700 mb-4">{{year}}</h2>
      <ul class="space-y-2">
        {{#each posts}}
        <li>
          <span class="text-gray-500 dark:text-gray-400 mr-2">{{formatted_date}}</span>
          <a href="posts/{{slug}}.html" class="hover:underline text-blue-600 dark:text-blue-400">{{title}}</a>
        </li>
        {{/each}}
      </ul>
    </section>
    {{/each}}
  </main>

  <!-- Footer -->
  <footer class="border-t border-gray-200 dark:border-gray-700 mt-16 py-6 text-center text-sm text-gray-500 dark:text-gray-400">
    &copy; 2025 Minimal Blog.
  </footer>

  <script>
    const toggle = document.getElementById('darkModeToggle');
    const htmlEl = document.documentElement;

    // Initialize toggle position based on current mode
    toggle.checked = htmlEl.classList.contains('dark');

    toggle.addEventListener('change', () => {
      htmlEl.classList.toggle('dark');
    });
  </script>

  <style>
    /* Move the dot when checked */
    input[type="checkbox"]:checked + div + .dot {
      transform: translateX(26px);
    }
  </style>
</body>
</html>
"#;

const POST_TEMPLATE: &str = r#"
<!DOCTYPE html>
<html lang="en" class="scroll-smooth">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>Clean Blog</title>

  <script src="https://cdn.tailwindcss.com"></script>
  <script>
    tailwind = {
      config: {
        darkMode: 'class'
      }
    };
  </script>
</head>

<body class="font-serif bg-white text-gray-900 dark:bg-gray-900 dark:text-gray-100 transition-colors duration-300">

  <!-- Header -->
  <header class="border-b border-gray-200 dark:border-gray-700">
    <div class="max-w-3xl mx-auto px-4 py-6 flex justify-between items-center">
      <h1 class="text-2xl font-semibold">
          <a href="/"> Blog Archive </a>
      </h1>
      <!-- Toggle Switch -->
      <label class="relative inline-flex items-center cursor-pointer">
        <input type="checkbox" id="darkModeToggle" class="sr-only peer" checked>
        <div class="w-11 h-6 bg-gray-300 rounded-full peer dark:bg-gray-700 peer-focus:ring-2 peer-focus:ring-blue-500 transition-all duration-300"></div>
        <div class="absolute left-0.5 top-0.5 bg-white dark:bg-gray-100 w-5 h-5 rounded-full transition-transform duration-300 peer-checked:translate-x-full"></div>
      </label>
    </div>
  </header>
  <!-- Blog Post -->
  <main class="max-w-3xl mx-auto px-6 py-16 space-y-10">
    <header>
      <h1 class="text-4xl font-bold mb-2">{{post.metadata.title}}</h1>
      <p class="text-base text-gray-600 dark:text-gray-400">May 26, 2025 · 4 min read</p>
    </header>
    <section class="pt-0">
      <div class="flex flex-wrap gap-3">
        {{#each post.metadata.tags}}
            <a href="\#" class="text-sm px-3 py-1 rounded-full bg-gray-100 text-gray-700 hover:bg-gray-200 dark:bg-gray-800 dark:text-gray-200 dark:hover:bg-gray-700 transition">
                {{this}}
            </a>
        {{/each}}
      </div>
    </section>


    <article class="prose text-xl/8 dark:prose-invert lg:prose-lg max-w-none">
        {{post.html_content}}
    </article>
  </main>

  <!-- Footer -->
  <footer class="border-t border-gray-200 dark:border-gray-700 mt-20 py-8 text-center text-sm text-gray-500 dark:text-gray-400">
    &copy; 2025 Minimal Blog.
  </footer>

  <!-- Toggle Script -->
  <script>
    const toggle = document.getElementById('darkModeToggle');
    const htmlEl = document.documentElement;
    toggle.checked = htmlEl.classList.contains('dark');
    toggle.addEventListener('change', () => htmlEl.classList.toggle('dark'));
  </script>
</body>
</html>
"#;







