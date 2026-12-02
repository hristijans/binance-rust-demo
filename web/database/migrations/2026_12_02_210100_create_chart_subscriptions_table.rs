use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("chart_subscriptions", |table| {
            table.id();
            table.string("symbol");
            table.string("interval");
            table.timestamp("expires_at");
            table.timestamps();

            table.unique(["symbol", "interval"]);
        })
        .await
}
