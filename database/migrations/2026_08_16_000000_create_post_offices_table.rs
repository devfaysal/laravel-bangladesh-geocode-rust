use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("post_offices", |table| {
            table.id();
            table.foreign_id("district_id");
            table.string("thana");
            table.string("thana_bn");
            table.string("name");
            table.string("bn_name");
            table.string("post_code");
            table.timestamps();
            table.index(["district_id"]);
        })
        .await
}
