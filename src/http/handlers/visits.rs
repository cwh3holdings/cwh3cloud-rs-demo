use laravel::prelude::*;

use crate::models::{DemoEvent, DemoEventKind};

/// Adds a row to the demo's table.
pub async fn store() -> laravel::Result<Redirect> {
    DemoEvent::record(DemoEventKind::Visit).await?;

    Ok(Redirect::back().with("status", "Added a row to the database."))
}
