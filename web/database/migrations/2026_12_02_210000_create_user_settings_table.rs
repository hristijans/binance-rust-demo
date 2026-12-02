use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("user_settings", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.json("watchlist").default(r#"["BTCUSDT","ETHUSDT"]"#);
            table.string("chart_interval").default("15m");
            table.string("home_currency").default("EUR");
            table.timestamps();

            table.unique(["user_id"]);
        })
        .await
}
