use laravel::model::{BelongsToMany, Draft, Faker, Hooks, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Post;

#[model(hooks)]
pub struct Tag {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub tenant_id: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub posts: BelongsToMany<Post>,
}

impl Hooks for Tag {
    async fn creating(tag: &mut Draft<Self>) -> laravel::Result<()> {
        if tag.get(Tag::tenant_id).is_none()
            && let Some(tenant) = moox_tenancy::current()
        {
            tag.set(Tag::tenant_id, Some(tenant.as_str().to_owned()));
        }
        Ok(())
    }
}

#[factory(Tag)]
pub struct TagFactory;

impl TagFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Tag> {
        create!(Tag {
            name: fake.unique().word(),
            slug: fake.unique().slug(),
        })
    }
}
