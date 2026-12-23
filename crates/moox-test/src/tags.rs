use laravel::pagination::Paginator;
use laravel::prelude::*;

use crate::models::Tag;

pub async fn index() -> laravel::Result<Json<Paginator<Tag>>> {
    let tags = Tag::query()
        .order_by(Tag::name)
        .order_by(Tag::id)
        .paginate(15)
        .await?;

    Ok(Json(tags))
}

pub async fn show(mut tag: Tag) -> laravel::Result<Json<Tag>> {
    tag.load(Tag::posts).await?;

    Ok(Json(tag))
}
