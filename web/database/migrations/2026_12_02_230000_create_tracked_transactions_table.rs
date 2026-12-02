use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tracked_transactions", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("chain");
            table.string("hash");
            table.string("status");
            table.big_integer("confirmations").default("0");
            table.big_integer("block_height").nullable();
            table.double("amount").default("0");
            table.double("fee").nullable();
            // False until the network has answered for this hash: a just-broadcast transaction can be unknown for a moment.
            table.boolean("seen").default("false");
            table.timestamps();

            table.unique(["user_id", "chain", "hash"]);
            table.index(["status"]);
        })
        .await
}
