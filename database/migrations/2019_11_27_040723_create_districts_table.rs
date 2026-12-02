use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("districts", |table| {
            table.id();
            table.foreign_id("division_id");
            table.string("name");
            table.string("bn_name").nullable();
            table.string("lat").nullable();
            table.string("lon").nullable();
            table.string("url").nullable();
            table.timestamps();
            table.index(["division_id"]);
        })
        .await
}
