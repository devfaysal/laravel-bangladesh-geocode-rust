use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("unions", |table| {
            table.id();
            table.foreign_id("upazila_id");
            table.string("name");
            table.string("bn_name").nullable();
            table.string("url").nullable();
            table.timestamps();
            table.index(["upazila_id"]);
        })
        .await
}
