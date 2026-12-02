#![doc = include_str!("../README.md")]

use laravel::container::Registrar;
use laravel::db::{self, Migrations};
use laravel::foundation::ServiceProvider;

mod commands;
pub mod models;
pub mod seeders;

fn migrations() -> Migrations {
    db::migrations!("database/migrations")
}

/// Registers the geocode migrations and console commands with the host application.
pub struct BangladeshGeocodeServiceProvider;

impl ServiceProvider for BangladeshGeocodeServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
        app.discover(env!("CARGO_CRATE_NAME"));
    }
}
