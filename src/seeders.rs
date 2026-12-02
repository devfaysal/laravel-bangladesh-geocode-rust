//! Repeatable imports keyed by the IDs assigned in the PHP package.

use std::collections::BTreeMap;

use laravel::db::{self, Values, seeder};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(untagged)]
enum Field {
    Id(i64),
    Text(Option<String>),
}

async fn import(table: &str, data: &str) -> laravel::Result<()> {
    let records: Vec<BTreeMap<String, Field>> = serde_json::from_str(data)?;
    let Some(first) = records.first() else {
        return Ok(());
    };
    let columns: Vec<&str> = first
        .keys()
        .map(String::as_str)
        .filter(|name| *name != "id")
        .collect();

    // Keep each statement below SQLite's legacy limit of 999 bind parameters.
    for batch in records.chunks(100) {
        let rows = batch
            .iter()
            .map(|record| {
                record
                    .iter()
                    .fold(Values::new(), |row, (name, field)| match field {
                        Field::Id(value) => row.set(name, *value),
                        Field::Text(value) => row.set(name, value.as_deref()),
                    })
            })
            .collect::<Vec<_>>();
        db::table(table)
            .upsert(rows, ["id"], columns.clone())
            .await?;
    }
    Ok(())
}

/// Import all five core datasets in one transaction.
#[seeder]
pub async fn bangladesh_geocode() -> laravel::Result<()> {
    db::transaction(async |_| {
        divisions().await?;
        districts().await?;
        upazilas().await?;
        unions().await?;
        post_offices().await
    })
    .await
}

/// Import the optional municipalities after seeding their parent upazilas.
#[seeder]
pub async fn pourashavas() -> laravel::Result<()> {
    db::transaction(async |_| import("unions", include_str!("../data/pourashavas.json")).await)
        .await
}

/// Import the bundled divisions.
#[seeder]
pub async fn divisions() -> laravel::Result<()> {
    db::transaction(async |_| import("divisions", include_str!("../data/divisions.json")).await)
        .await
}

/// Import the bundled districts.
#[seeder]
pub async fn districts() -> laravel::Result<()> {
    db::transaction(async |_| import("districts", include_str!("../data/districts.json")).await)
        .await
}

/// Import the bundled upazilas.
#[seeder]
pub async fn upazilas() -> laravel::Result<()> {
    db::transaction(async |_| import("upazilas", include_str!("../data/upazilas.json")).await).await
}

/// Import the bundled unions.
#[seeder]
pub async fn unions() -> laravel::Result<()> {
    db::transaction(async |_| import("unions", include_str!("../data/unions.json")).await).await
}

/// Import the bundled post offices.
#[seeder]
pub async fn post_offices() -> laravel::Result<()> {
    db::transaction(async |_| {
        import("post_offices", include_str!("../data/post_offices.json")).await
    })
    .await
}
