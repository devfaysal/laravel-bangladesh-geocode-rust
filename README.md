# Bangladesh Geocode for Laravel for Rust

Use Bangladesh’s administrative hierarchy and post offices in a Laravel for Rust application. The crate embeds the English and Bangla names, government website addresses, available district coordinates, and postal codes from the PHP package.

## Installation

From a Laravel for Rust application using Rust 1.99 or newer and Laravel for Rust 0.1.4, add the [crate from crates.io](https://crates.io/crates/laravel-bangladesh-geocode).

```sh
cargo add laravel-bangladesh-geocode
```

If you are developing the package alongside your application, use `cargo add --path ../laravel-bangladesh-geocode-rust` instead.

### Register the service provider

After `cargo add`, register `BangladeshGeocodeServiceProvider` in **your application’s `src/app.rs`**. This step enables the package migrations and the `BangladeshGeocode:*` commands.

Import the provider at the top of the file. In your existing `configure()` function, add `.with_providers(...)` to the `Application::configure()` chain alongside your existing configuration. If you already have a `.with_providers(...)` block, add just the `providers.add(...)` line inside it.

```rust
use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel_bangladesh_geocode::BangladeshGeocodeServiceProvider;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(BangladeshGeocodeServiceProvider);
        })
        // Continue with your application's existing migrations, routes, and middleware.
}
```

From the application root, verify that Laravel recognizes the command before loading data.

```sh
laravel BangladeshGeocode:setup --help
```

If Laravel reports `unknown command`, check that the application you are running includes the provider registration above.

### Choose a database

The package uses your application’s default database connection. Enable the matching feature on the application’s existing `laravel-rust` dependency in `Cargo.toml`, then set the connection in the application’s `.env`.

| Database | Feature on `laravel-rust` | URL scheme | Package verification |
| --- | --- | --- | --- |
| MySQL | `database-mysql` | `mysql://` | Setup, refresh, and pourashava commands tested on MySQL 8.4 |
| SQLite | `database-sqlite` | `sqlite:` | Covered by the automated integration tests |
| PostgreSQL | `database-postgres` | `postgres://` | Untested with this package |
| MariaDB | `database-mysql` | `mariadb://` | Untested with this package |

For a local **MySQL** database named `rust`, supply your database credentials.

```dotenv
DB_CONNECTION=mysql
DATABASE_URL=mysql://USERNAME:PASSWORD@127.0.0.1:3306/rust
```

For a persistent **SQLite** database, use a file in the application’s writable `storage/app` directory.

```dotenv
DB_CONNECTION=sqlite
DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc
```

### Load the data

Run setup from the application root.

```sh
laravel BangladeshGeocode:setup
```

Applications without the launcher can run the same command with `cargo run -- BangladeshGeocode:setup`.

## Commands and data

| Command | Effect |
| --- | --- |
| `BangladeshGeocode:setup` | Run pending geocode migrations and seed all five core tables. |
| `BangladeshGeocode:addnew` | Refresh all five core tables in one transaction. Run setup first. |
| `BangladeshGeocode:addpourashava` | Add or refresh municipalities in the unions table. Run after setup. |

| Model | Table | Core rows | Relationships |
| --- | --- | ---: | --- |
| `Division` | `divisions` | 8 | districts |
| `District` | `districts` | 64 | division, upazilas, post offices |
| `Upazila` | `upazilas` | 495 | district, unions |
| `Union` | `unions` | 4,548 | upazila |
| `PostOffice` | `post_offices` | 1,357 | district |

The optional import adds 330 pourashavas. They appear in the same `upazila.unions()` query as regular unions. Post offices belong to districts and have separate thana names and four-digit postal codes stored as strings.

Each import matches by the original numeric ID. Rerunning it restores missing bundled records and overwrites bundled fields at matching IDs. Custom rows with other IDs survive, including retired union IDs already present in an older installation. Use `--force` for unattended production imports.

## Query the models

```rust
use laravel_bangladesh_geocode::models::{District, Division, Upazila};

async fn districts_of_dhaka() -> laravel::Result<Vec<District>> {
    let dhaka = Division::query().filter(Division::name.eq("Dhaka")).first_or_fail().await?;
    dhaka.districts().order_by(District::name.asc()).get().await
}

async fn upazilas_of(district_id: i64) -> laravel::Result<Vec<Upazila>> {
    let district = District::find_or_fail(district_id).await?;
    district.upazilas().order_by(Upazila::name.asc()).get().await
}
```

For dependent address dropdowns, use the selected division’s districts, the selected district’s upazilas, and the selected upazila’s unions. Submit IDs and validate that each child belongs to the submitted parent.

## Individual seeders

Applications can call functions such as `laravel_bangladesh_geocode::seeders::post_offices().await?` from their own seeder. To expose these functions to the framework’s `db:seed` command, add seeder discovery to the application builder.

```rust,ignore
.with_seeders(|seeders, _| {
    seeders.discover("laravel_bangladesh_geocode");
})
```

For example, run `laravel db:seed post_offices` after migrations to refresh postal data alone.

## Development and data source

Run `cargo test` to exercise setup, relationships, repeat imports, transaction rollback, and production confirmation using private in-memory SQLite databases.

For release verification, run `cargo publish --dry-run --locked --features laravel-rust/database-mysql`. The feature selects MySQL for Cargo’s verification build. Each consuming application selects its own driver.

The datasets preserve the IDs and text from Faysal Ahamed’s PHP package at revision `2925942`. Nuhil Mehdy supplied the original division, district, and upazila data. [PHP source snapshot](https://github.com/devfaysal/laravel-bangladesh-geocode/tree/29259425d39468d8cb434e647af707541762dd60) · [Original dataset](https://github.com/nuhil/bangladesh-geocode)

Distributed under the [MIT license](LICENSE.md).
