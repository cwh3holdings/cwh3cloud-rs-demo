use std::path::PathBuf;

use laravel::prelude::*;
use serde::Serialize;

/// How many lines the demo keeps in its file under `storage`.
const KEEP_LINES: usize = 50;

/// What the demo's file under `storage` holds.
#[derive(Serialize)]
pub struct StorageSummary {
    pub lines: usize,
    pub last_line: Option<String>,
}

fn notes_path() -> PathBuf {
    laravel::config().app.storage_path("app/demo/notes.txt")
}

/// Adds a line with the time to a file under `storage` on the Shared Server, which lasts between
/// Deployments but not a rebuilt server. The Storage Service's S3 bucket is `bucket_notes`.
pub async fn store() -> laravel::Result<Redirect> {
    let path = notes_path();
    if let Some(folder) = path.parent() {
        tokio::fs::create_dir_all(folder).await?;
    }

    let existing = tokio::fs::read_to_string(&path).await.unwrap_or_default();
    let mut lines: Vec<String> = existing.lines().map(str::to_owned).collect();
    lines.push(format!("Written at {}", laravel::now().format("%Y-%m-%d %H:%M:%S %Z")));
    let start = lines.len().saturating_sub(KEEP_LINES);
    let mut contents = lines[start..].join("\n");
    contents.push('\n');
    tokio::fs::write(&path, contents).await?;

    Ok(Redirect::back().with("status", "Wrote a line to a file in storage."))
}

/// Reads the file back for the demo page.
pub async fn summary() -> StorageSummary {
    let contents = tokio::fs::read_to_string(notes_path()).await.unwrap_or_default();

    StorageSummary {
        lines: contents.lines().count(),
        last_line: contents.lines().last().map(str::to_owned),
    }
}
