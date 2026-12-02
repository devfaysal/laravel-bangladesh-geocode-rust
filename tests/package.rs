use laravel::db::{self, values};
use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use laravel_bangladesh_geocode::BangladeshGeocodeServiceProvider;
use laravel_bangladesh_geocode::models::{District, Division, PostOffice, Union, Upazila};

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("DATABASE_URL", "sqlite::memory:")
        .with_providers(|providers| {
            providers.add(BangladeshGeocodeServiceProvider);
        })
}

fn fresh() -> Application {
    configure().create()
}

fn production() -> Application {
    configure().with_env("APP_ENV", "production").create()
}

#[laravel::test(app = fresh)]
async fn setup_creates_the_schema_and_loads_the_hierarchy(app: Application) -> laravel::Result<()> {
    app.command("BangladeshGeocode:setup")
        .await
        .assert_successful();
    for (table, count) in [
        ("divisions", 8),
        ("districts", 64),
        ("upazilas", 495),
        ("unions", 4548),
        ("post_offices", 1357),
    ] {
        app.assert_database_count(table, count).await;
    }
    let division = Division::find_or_fail(1).await?;
    assert_eq!(division.bn_name.as_deref(), Some("চট্টগ্রাম"));
    let district = division
        .districts()
        .filter(District::id.eq(1))
        .first_or_fail()
        .await?;
    let upazila = district
        .upazilas()
        .filter(Upazila::id.eq(1))
        .first_or_fail()
        .await?;
    let union = upazila
        .unions()
        .filter(Union::id.eq(1))
        .first_or_fail()
        .await?;
    assert_eq!(union.name, "Subil");
    let office = District::find_or_fail(47)
        .await?
        .post_offices()
        .filter(PostOffice::id.eq(1))
        .first_or_fail()
        .await?;
    assert_eq!(office.post_code, "1360");
    assert_eq!(office.district().first_or_fail().await?.name, "Dhaka");
    assert_eq!(Union::find_or_fail(4550).await?.url, None);
    Ok(())
}

#[laravel::test(app = fresh)]
async fn refresh_repairs_data_and_preserves_custom_and_optional_rows(
    app: Application,
) -> laravel::Result<()> {
    app.command("BangladeshGeocode:setup")
        .await
        .assert_successful();
    db::table("unions")
        .insert(values! { id: 9000_i64, upazila_id: 1_i64, name: "Custom union" })
        .await?;
    db::table("districts")
        .filter(db::col("id").eq(1))
        .update(values! { name: "Outdated" })
        .await?;
    db::table("post_offices")
        .filter(db::col("id").eq(144))
        .delete()
        .await?;
    for command in [
        "BangladeshGeocode:addpourashava",
        "BangladeshGeocode:addpourashava",
        "BangladeshGeocode:addnew",
        "BangladeshGeocode:setup",
    ] {
        app.command(command).await.assert_successful();
    }
    assert_eq!(District::find_or_fail(1).await?.name, "Comilla");
    assert_eq!(PostOffice::find_or_fail(144).await?.post_code, "7910");
    assert_eq!(Union::find_or_fail(9000).await?.name, "Custom union");
    assert_eq!(Union::find_or_fail(5001).await?.name, "Chandina Pourashava");
    app.assert_database_count("unions", 4879).await;
    Ok(())
}

#[laravel::test(app = production)]
async fn production_commands_require_confirmation(app: Application) {
    for command in [
        "BangladeshGeocode:setup",
        "BangladeshGeocode:addnew",
        "BangladeshGeocode:addpourashava",
    ] {
        app.command(command).await.assert_exit_code(1);
    }
    app.command("BangladeshGeocode:setup --force")
        .await
        .assert_successful();
}

#[laravel::test(app = fresh)]
async fn failed_import_rolls_back_and_can_be_retried(app: Application) -> laravel::Result<()> {
    app.command("migrate").await.assert_successful();
    db::query!("CREATE TRIGGER reject_post_offices BEFORE INSERT ON post_offices BEGIN SELECT RAISE(ABORT, 'reject import'); END").statement().await?;
    app.command("BangladeshGeocode:addnew")
        .await
        .assert_failed();
    app.assert_database_count("divisions", 0).await;
    db::query!("DROP TRIGGER reject_post_offices")
        .statement()
        .await?;
    app.command("BangladeshGeocode:addnew")
        .await
        .assert_successful();
    app.assert_database_count("post_offices", 1357).await;
    Ok(())
}

fn with_seeders() -> Application {
    configure()
        .with_seeders(|seeders, _| {
            seeders.discover("laravel_bangladesh_geocode");
        })
        .create()
}

#[laravel::test(app = with_seeders)]
async fn refreshing_only_post_offices_preserves_local_district_edits(
    app: Application,
) -> laravel::Result<()> {
    app.command("BangladeshGeocode:setup")
        .await
        .assert_successful();
    db::table("districts")
        .filter(db::col("id").eq(47))
        .update(values! { name: "Local name" })
        .await?;
    db::table("post_offices")
        .filter(db::col("id").eq(1))
        .delete()
        .await?;
    app.command("db:seed post_offices")
        .await
        .assert_successful();
    assert_eq!(PostOffice::find_or_fail(1).await?.post_code, "1360");
    assert_eq!(District::find_or_fail(47).await?.name, "Local name");
    Ok(())
}
