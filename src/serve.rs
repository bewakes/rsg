use std::path::PathBuf;

use anyhow::Result;
use warp::Filter;

pub async fn serve_site(output_dir: PathBuf, host: String, port: u16) -> Result<()> {
    if !output_dir.exists() {
        return Err(anyhow::anyhow!(
            "Output directory {:?} does not exist. Run 'rsg build' first.",
            output_dir
        ));
    }

    let files = warp::fs::dir(output_dir.clone());

    // Handle index.html for directory requests
    let index = warp::get()
        .and(warp::path::end())
        .and(warp::fs::file(output_dir.join("index.html")));

    let routes = index.or(files);

    println!("Serving site at http://{host}:{port}");
    println!("Press Ctrl+C to stop");

    warp::serve(routes)
        .run((host.parse::<std::net::IpAddr>()?, port))
        .await;

    Ok(())
}
