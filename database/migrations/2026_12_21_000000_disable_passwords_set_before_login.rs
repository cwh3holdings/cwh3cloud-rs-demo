use laravel::db::Transaction;

/// The starter's seeder made an account with a password anyone can look up. Nobody could sign in
/// before now, so no password in this table is in use: each account needs a `users:invite` link.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("UPDATE users SET password = '!'").statement().await?;

    Ok(())
}
