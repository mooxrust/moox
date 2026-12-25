use laravel::model::{BelongsToMany, Draft, Faker, Hooks, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Tag;

#[model(hooks)]
pub struct Post {
    pub id: u64,
    pub title: String,
    pub slug: String,
    pub tenant_id: Option<String>,
    pub body: String,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub tags: BelongsToMany<Tag>,
}

impl Hooks for Post {
    async fn creating(post: &mut Draft<Self>) -> laravel::Result<()> {
        if post.get(Post::tenant_id).is_none()
            && let Some(tenant) = moox_tenancy::current()
        {
            post.set(Post::tenant_id, Some(tenant.as_str().to_owned()));
        }
        Ok(())
    }
}

#[factory(Post)]
pub struct PostFactory;

impl PostFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Post> {
        create!(Post {
            title: fake.sentence(),
            slug: fake.unique().slug(),
            body: fake.paragraph(),
            published_at: laravel::now(),
        })
    }
}
