use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("process_stats", |table| {
            table.id();
            table.string("name").unique();
            table.big_integer("pid");
            table.double("cpu_percent");
            table.big_integer("memory_bytes");
            table.big_integer("threads");
            table.big_integer("uptime_secs");
            table.text("metrics");
            table.big_integer("reported_ms");
        })
        .await
}
