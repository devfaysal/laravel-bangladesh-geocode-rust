use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;

#[model]
pub struct Division {
    pub id: i64,
    pub name: String,
    pub bn_name: Option<String>,
    pub url: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[has_many]
    pub districts: HasMany<District>,
}

#[model]
pub struct District {
    pub id: i64,
    pub division_id: i64,
    pub name: String,
    pub bn_name: Option<String>,
    pub lat: Option<String>,
    pub lon: Option<String>,
    pub url: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub division: BelongsTo<Division>,

    #[has_many]
    pub upazilas: HasMany<Upazila>,

    #[has_many]
    pub post_offices: HasMany<PostOffice>,
}

#[model]
pub struct Upazila {
    pub id: i64,
    pub district_id: i64,
    pub name: String,
    pub bn_name: Option<String>,
    pub url: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub district: BelongsTo<District>,

    #[has_many]
    pub unions: HasMany<Union>,
}

#[model]
pub struct Union {
    pub id: i64,
    pub upazila_id: i64,
    pub name: String,
    pub bn_name: Option<String>,
    pub url: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub upazila: BelongsTo<Upazila>,
}

#[model]
pub struct PostOffice {
    pub id: i64,
    pub district_id: i64,
    pub thana: String,
    pub thana_bn: String,
    pub name: String,
    pub bn_name: String,
    pub post_code: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub district: BelongsTo<District>,
}
