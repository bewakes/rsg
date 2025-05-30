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

    fs::write(
        path.join("templates/layout.hbs"),
        include_str!("../templates/default/layout.hbs"),
    )?;
    fs::write(
        path.join("templates/post.hbs"),
        include_str!("../templates/default/post.hbs"),
    )?;
    fs::write(
        path.join("templates/index.hbs"),
        include_str!("../templates/default/index.hbs"),
    )?;

    fs::write(
        path.join("templates/tag.hbs"),
        include_str!("../templates/default/tag.hbs"),
    )?;


    fs::write(
        path.join("content/hello-world.md"),
        include_str!("../templates/sample-post.md"),
    )?;

    fs::write(
        path.join("static/style.css"),
        include_str!("../static/style.css"),
    )?;

    println!("Site initialized! Edit the files and run 'rsg build' to generate your site.");
    Ok(())
}
