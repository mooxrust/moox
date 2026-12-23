use laravel::db::seeder;

use moox_test_crate::{Post, Tag};

#[seeder(without_events)]
pub async fn posts() -> laravel::Result<()> {
    let tags = Tag::factory().count(8).create().await?;
    let posts = Post::factory().count(24).create().await?;

    for (index, post) in posts.iter().enumerate() {
        let count = (index % 3) + 1;
        let selected: Vec<&Tag> = (0..count)
            .map(|offset| &tags[(index + offset) % tags.len()])
            .collect();
        post.tags().attach(selected).await?;
    }

    Ok(())
}
