use laravel::console::{Console, command};
use laravel::db;
use laravel_database::db::migrations::Migrator;

use crate::seeders;

/// Create the geocode tables and import the bundled records.
#[command("BangladeshGeocode:setup")]
pub async fn setup(console: &mut Console, #[arg(long)] force: bool) -> laravel::Result<u8> {
    if !confirmed(console, force).await? {
        return Ok(1);
    }
    Migrator {
        connection: db::default_connection()?,
        migrations: &crate::migrations(),
    }
    .migrate(|name| console.step(name))
    .await?;
    seeders::bangladesh_geocode().await?;
    console.success("Bangladesh geocode setup complete.");
    Ok(0)
}

/// Insert missing geocode records and update existing records by ID.
#[command("BangladeshGeocode:addnew")]
pub async fn add_new(console: &mut Console, #[arg(long)] force: bool) -> laravel::Result<u8> {
    if !confirmed(console, force).await? {
        return Ok(1);
    }
    seeders::bangladesh_geocode().await?;
    console.success("Geocode records updated.");
    Ok(0)
}

/// Import the optional pourashavas into the unions table.
#[command("BangladeshGeocode:addpourashava")]
pub async fn add_pourashava(
    console: &mut Console,
    #[arg(long)] force: bool,
) -> laravel::Result<u8> {
    if !confirmed(console, force).await? {
        return Ok(1);
    }
    seeders::pourashavas().await?;
    console.success("Pourashavas imported.");
    Ok(0)
}

async fn confirmed(console: &mut Console, force: bool) -> laravel::Result<bool> {
    if force || !laravel::config().app.env.is_production() {
        return Ok(true);
    }
    Ok(console
        .confirm("Update Bangladesh geocode data in production?")
        .default(false)
        .await?)
}
