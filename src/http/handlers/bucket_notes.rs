use laravel::config::filesystems::DiskConfig;
use laravel::prelude::*;
use laravel::storage;
use serde::Serialize;

/// The file the demo keeps in the Site's S3 bucket.
const NOTES: &str = "demo/notes.txt";

/// How many lines the demo keeps in the file.
const KEEP_LINES: usize = 50;

/// What the Storage Service card shows: whether the Site's default disk is its S3 bucket, and
/// what the demo's file there holds.
#[derive(Serialize)]
pub struct BucketSummary {
    /// Whether `FILESYSTEM_DISK` is `s3`, which setting up Storage in the Console does.
    pub is_set_up: bool,
    pub bucket: Option<String>,
    pub lines: usize,
    pub last_line: Option<String>,
    /// Why the bucket couldn't be read, such as a missing permission.
    pub problem: Option<String>,
}

fn is_set_up() -> bool {
    laravel::config().filesystems.default == "s3"
}

fn bucket_name() -> Option<String> {
    match laravel::config().filesystems.disks.get("s3") {
        Some(DiskConfig::S3(disk)) if !disk.bucket.is_empty() => Some(disk.bucket.clone()),
        _ => None,
    }
}

async fn read() -> laravel::Result<String> {
    let disk = storage::disk("s3")?;
    if !disk.exists(NOTES).await? {
        return Ok(String::new());
    }
    let contents = disk.get(NOTES).await?;

    Ok(String::from_utf8_lossy(&contents).into_owned())
}

/// Adds a line with the time to a file in the Site's S3 bucket.
pub async fn store() -> laravel::Result<Redirect> {
    if !is_set_up() {
        return Ok(Redirect::back().with("status", "Storage isn't set up for this Site yet."));
    }

    match append().await {
        Ok(()) => Ok(Redirect::back().with("status", "Wrote a line to a file in the S3 bucket.")),
        Err(error) => {
            tracing::error!(%error, "couldn't write the demo's file in the S3 bucket");
            Ok(Redirect::back().with("status", "Couldn't write to the S3 bucket. The Site's log says why."))
        }
    }
}

async fn append() -> laravel::Result<()> {
    let existing = read().await?;
    let mut lines: Vec<String> = existing.lines().map(str::to_owned).collect();
    lines.push(format!("Written at {}", laravel::now().format("%Y-%m-%d %H:%M:%S %Z")));
    let start = lines.len().saturating_sub(KEEP_LINES);
    let mut contents = lines[start..].join("\n");
    contents.push('\n');
    storage::disk("s3")?.put(NOTES, contents).await
}

/// Reads the file back for the demo page, or says why it can't.
pub async fn summary() -> BucketSummary {
    let mut summary = BucketSummary {
        is_set_up: is_set_up(),
        bucket: bucket_name(),
        lines: 0,
        last_line: None,
        problem: None,
    };
    if !summary.is_set_up {
        return summary;
    }

    match read().await {
        Ok(contents) => {
            summary.lines = contents.lines().count();
            summary.last_line = contents.lines().last().map(str::to_owned);
        }
        Err(error) => {
            tracing::warn!(%error, "couldn't read the demo's file in the S3 bucket");
            summary.problem = Some("The bucket couldn't be read. The Site's log says why.".to_owned());
        }
    }

    summary
}
