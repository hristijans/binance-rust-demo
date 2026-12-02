use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("price_alerts", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("symbol");
            table.string("direction");
            table.double("target_price");
            table.timestamp("triggered_at").nullable();
            table.double("triggered_price").nullable();
            table.timestamps();

            table.index(["user_id", "triggered_at"]);
        })
        .await
}
