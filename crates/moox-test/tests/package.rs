use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use moox_test_crate::{MooxTestServiceProvider, Post, Tag};

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("DB_CONNECTION", "postgres"),
            ("DATABASE_URL", "postgres://postgres@127.0.0.1/moox_test"),
        ])
        .with_providers(|providers| {
            providers.add(MooxTestServiceProvider);
        })
        .refresh_database()
}

fn create() -> Application {
    configure().create()
}

#[laravel::test(app = create)]
async fn the_status_api_reports_ok(app: Application) {
    app.get("/api/status")
        .await
        .assert_ok()
        .assert_json(json!({ "name": "moox-test", "status": "ok" }));
}

#[laravel::test(app = create)]
async fn the_frontend_page_renders(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_see("Moox Test")
        .assert_see("id=\"root\"");
}

#[laravel::test(app = create)]
async fn a_client_route_returns_the_shell(app: Application) {
    app.get("/posts")
        .await
        .assert_ok()
        .assert_see("Moox Test")
        .assert_see("id=\"root\"");
}

#[laravel::test(app = create)]
async fn the_posts_api_lists_seeded_posts(app: Application) -> laravel::Result<()> {
    let tag = Tag::factory().create().await?;
    let post = Post::factory().create().await?;
    post.tags().attach(&tag).await?;

    app.get("/api/posts")
        .await
        .assert_ok()
        .assert_json_path("total", 1)
        .assert_json_path("data.0.title", post.title.as_str())
        .assert_json_path("data.0.tags.0.name", tag.name.as_str());

    Ok(())
}

#[laravel::test(app = create)]
async fn the_posts_api_shows_a_post_with_tags(app: Application) -> laravel::Result<()> {
    let tag = Tag::factory().create().await?;
    let post = Post::factory().create().await?;
    post.tags().attach(&tag).await?;

    app.get(format!("/api/posts/{}", post.id))
        .await
        .assert_ok()
        .assert_json_path("id", post.id)
        .assert_json_path("tags.0.slug", tag.slug.as_str());

    Ok(())
}

#[laravel::test(app = create)]
async fn a_missing_post_returns_not_found(app: Application) {
    app.get("/api/posts/999999").await.assert_not_found();
}

#[laravel::test(app = create)]
async fn the_tags_api_lists_and_shows_tags(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;
    let tag = Tag::factory().create().await?;
    tag.posts().attach(&post).await?;

    app.get("/api/tags")
        .await
        .assert_ok()
        .assert_json_path("total", 1)
        .assert_json_path("data.0.name", tag.name.as_str());

    app.get(format!("/api/tags/{}", tag.id))
        .await
        .assert_ok()
        .assert_json_path("id", tag.id)
        .assert_json_path("posts.0.slug", post.slug.as_str());

    Ok(())
}

#[laravel::test(app = create)]
async fn a_missing_tag_returns_not_found(app: Application) {
    app.get("/api/tags/999999").await.assert_not_found();
}
