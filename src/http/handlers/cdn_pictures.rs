use laravel::config::filesystems::DiskConfig;
use laravel::prelude::*;
use laravel::storage;
use laravel::stream::TryStreamExt;
use serde::Serialize;

/// The folder the demo keeps its picture in. The CDN serves only the bucket's `public/` folder.
const FOLDER: &str = "public/demo";

/// What the CDN Service card shows.
#[derive(Serialize)]
pub struct CdnSummary {
    /// Whether files have a CDN address, which setting up the CDN in the Console puts in `AWS_URL`.
    pub is_set_up: bool,
    pub base_url: Option<String>,
    pub picture_url: Option<String>,
    /// Why the bucket couldn't be read, such as a missing permission.
    pub problem: Option<String>,
}

fn base_url() -> Option<String> {
    let filesystems = &laravel::config().filesystems;
    match filesystems.disks.get("s3") {
        Some(DiskConfig::S3(disk)) if filesystems.default == "s3" => {
            disk.public_url.clone().filter(|url| !url.is_empty())
        }
        _ => None,
    }
}

async fn pictures() -> laravel::Result<Vec<String>> {
    storage::disk("s3")?.files(FOLDER).try_collect().await
}

/// Publishes a picture with the time on it, which the page then loads from the CDN.
pub async fn store() -> laravel::Result<Redirect> {
    if base_url().is_none() {
        return Ok(Redirect::back().with("status", "The CDN isn't set up for this Site yet."));
    }

    match publish().await {
        Ok(()) => Ok(Redirect::back().with("status", "Published a new picture for the CDN.")),
        Err(error) => {
            tracing::error!(%error, "couldn't publish the demo's picture");
            Ok(Redirect::back().with("status", "Couldn't publish the picture. The Site's log says why."))
        }
    }
}

/// Saves a new picture and deletes the ones before it. The CDN keeps each file for a day, so
/// every picture gets a name of its own.
async fn publish() -> laravel::Result<()> {
    let disk = storage::disk("s3")?;
    let older = pictures().await?;
    let now = laravel::now();
    let path = format!("{FOLDER}/picture-{}.svg", now.format("%Y%m%d-%H%M%S"));

    disk.put(&path, draw(&now.format("%Y-%m-%d %H:%M:%S %Z"))).await?;
    for old in older.iter().filter(|old| **old != path) {
        disk.delete(old).await?;
    }

    Ok(())
}

fn draw(time: &str) -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="320" height="120" viewBox="0 0 320 120" font-family="sans-serif" text-anchor="middle">
    <rect width="320" height="120" fill="#14532d"/>
    <text x="160" y="54" font-size="20" font-weight="bold" fill="#ffffff">Served by the CDN</text>
    <text x="160" y="82" font-size="14" fill="#dbf5e7">Published {time}</text>
</svg>
"##
    )
}

/// Finds the newest picture for the demo page, or says why it can't.
pub async fn summary() -> CdnSummary {
    let base_url = base_url();
    let mut summary = CdnSummary {
        is_set_up: base_url.is_some(),
        base_url,
        picture_url: None,
        problem: None,
    };
    if !summary.is_set_up {
        return summary;
    }

    match newest_url().await {
        Ok(url) => summary.picture_url = url,
        Err(error) => {
            tracing::warn!(%error, "couldn't list the demo's pictures in the S3 bucket");
            summary.problem = Some("The bucket couldn't be read. The Site's log says why.".to_owned());
        }
    }

    summary
}

async fn newest_url() -> laravel::Result<Option<String>> {
    // The names hold the time, so the last one is the newest...
    match pictures().await?.into_iter().max() {
        Some(path) => Ok(Some(storage::disk("s3")?.url(&path).await?.to_string())),
        None => Ok(None),
    }
}
