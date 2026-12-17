use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("demo_events", |table| {
            table.id();
            table.string("kind");
            table.timestamps();

            table.index(["kind", "created_at"]);
        })
        .await
}
