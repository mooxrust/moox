use std::sync::Arc;

use laravel::http::Request;
use moox_api::{
    ApiKind, Column, Definition, EmptyState, Field, FieldKind, ListUi, Permission, Resource,
};
use serde_json::{Value, json};
use spatie_query_builder::{AllowedFilter, AllowedInclude, QueryBuilder, QueryBuilderRequest};

use crate::models::{Post, Tag};

pub fn definition() -> Definition {
    Definition::new("test").resource(posts()).resource(tags())
}

fn posts() -> Resource {
    Resource::new("posts", ApiKind::Admin, Permission::new("admin"))
        .field(Field::locked("id", FieldKind::Integer))
        .field(Field::visible("title", FieldKind::String))
        .field(Field::visible("slug", FieldKind::String))
        .field(Field::visible("body", FieldKind::String))
        .field(Field::visible("published_at", FieldKind::Timestamp))
        .field(Field::visible("created_at", FieldKind::Timestamp))
        .field(Field::visible("updated_at", FieldKind::Timestamp))
        .field(Field::hidden("tenant_id", FieldKind::String))
        .sort("id")
        .sort("title")
        .sort("slug")
        .sort("published_at")
        .sort("created_at")
        .filter("title", "title")
        .filter("slug", "slug")
        .search(&["title", "slug", "body"])
        .include("tags")
        .default_order("-published_at")
        .page_size(15, 50)
        .list_ui(ListUi {
            title: "Posts",
            description: "Posts of the test area.",
            actions: Vec::new(),
            search: true,
            filters: vec!["title", "slug"],
            views: vec!["table"],
            columns: vec![
                Column {
                    field: "title",
                    label: "Title",
                },
                Column {
                    field: "slug",
                    label: "Slug",
                },
                Column {
                    field: "published_at",
                    label: "Published",
                },
            ],
            row_actions: Vec::new(),
            pagination: true,
            empty: EmptyState {
                title: "No posts",
                description: "Create a post to fill this list.",
            },
        })
        .handlers(
            Arc::new(|request| Box::pin(list_posts(request))),
            Arc::new(|request, id| Box::pin(show_post(request, id))),
        )
}

fn tags() -> Resource {
    Resource::new("tags", ApiKind::Admin, Permission::new("admin"))
        .field(Field::locked("id", FieldKind::Integer))
        .field(Field::visible("name", FieldKind::String))
        .field(Field::visible("slug", FieldKind::String))
        .field(Field::visible("created_at", FieldKind::Timestamp))
        .field(Field::visible("updated_at", FieldKind::Timestamp))
        .field(Field::hidden("tenant_id", FieldKind::String))
        .sort("id")
        .sort("name")
        .sort("slug")
        .filter("name", "name")
        .filter("slug", "slug")
        .search(&["name", "slug"])
        .include("posts")
        .default_order("name")
        .page_size(15, 50)
        .list_ui(ListUi {
            title: "Tags",
            description: "Tags of the test area.",
            actions: Vec::new(),
            search: true,
            filters: vec!["name", "slug"],
            views: vec!["table"],
            columns: vec![
                Column {
                    field: "name",
                    label: "Name",
                },
                Column {
                    field: "slug",
                    label: "Slug",
                },
            ],
            row_actions: Vec::new(),
            pagination: true,
            empty: EmptyState {
                title: "No tags",
                description: "Create a tag to fill this list.",
            },
        })
        .handlers(
            Arc::new(|request| Box::pin(list_tags(request))),
            Arc::new(|request, id| Box::pin(show_tag(request, id))),
        )
}

async fn list_posts(request: Request) -> laravel::Result<Value> {
    let query = parse_resource(&request, "posts")?;
    let builder = QueryBuilder::new(Post::query(), query.builder)
        .allowed_filters([
            AllowedFilter::partial("title", Post::title),
            AllowedFilter::exact("slug").internal_name("slug"),
            AllowedFilter::callback("search", |query, value| {
                let term = value_string(value);
                Ok(query.filter(
                    Post::title.contains(&term)
                        | Post::slug.contains(&term)
                        | Post::body.contains(&term),
                ))
            }),
        ])
        .allowed_sorts(["id", "title", "slug", "published_at", "created_at"])
        .default_sort("-published_at")
        .allowed_includes([AllowedInclude::callback("tags", |query| {
            Ok(query.with(Post::tags))
        })]);
    let page = builder
        .paginate(query.per_page, query.page)
        .await
        .map_err(query_error)?;
    Ok(list_json(
        page.items().iter().map(post_json).collect(),
        page.current_page(),
        page.last_page(),
        query.per_page,
        page.total(),
    ))
}

async fn show_post(request: Request, id: u64) -> laravel::Result<Value> {
    let builder = QueryBuilderRequest::from_request(&request).map_err(query_error)?;
    let mut post = QueryBuilder::new(Post::query().filter(Post::id.eq(id)), builder)
        .allowed_includes([AllowedInclude::callback("tags", |query| {
            Ok(query.with(Post::tags))
        })])
        .first()
        .await
        .map_err(query_error)?
        .ok_or_else(|| laravel::abort(404))?;
    if request_wants_include(&request, "tags") && post.tags.is_empty() {
        post.load(Post::tags).await?;
    }
    Ok(json!({ "data": post_json(&post) }))
}

async fn list_tags(request: Request) -> laravel::Result<Value> {
    let query = parse_resource(&request, "tags")?;
    let builder = QueryBuilder::new(Tag::query(), query.builder)
        .allowed_filters([
            AllowedFilter::partial("name", Tag::name),
            AllowedFilter::exact("slug").internal_name("slug"),
            AllowedFilter::callback("search", |query, value| {
                let term = value_string(value);
                Ok(query.filter(Tag::name.contains(&term) | Tag::slug.contains(&term)))
            }),
        ])
        .allowed_sorts(["id", "name", "slug"])
        .default_sort("name")
        .allowed_includes([AllowedInclude::callback("posts", |query| {
            Ok(query.with(Tag::posts))
        })]);
    let page = builder
        .paginate(query.per_page, query.page)
        .await
        .map_err(query_error)?;
    Ok(list_json(
        page.items().iter().map(tag_json).collect(),
        page.current_page(),
        page.last_page(),
        query.per_page,
        page.total(),
    ))
}

async fn show_tag(request: Request, id: u64) -> laravel::Result<Value> {
    let builder = QueryBuilderRequest::from_request(&request).map_err(query_error)?;
    let mut tag = QueryBuilder::new(Tag::query().filter(Tag::id.eq(id)), builder)
        .allowed_includes([AllowedInclude::callback("posts", |query| {
            Ok(query.with(Tag::posts))
        })])
        .first()
        .await
        .map_err(query_error)?
        .ok_or_else(|| laravel::abort(404))?;
    if request_wants_include(&request, "posts") && tag.posts.is_empty() {
        tag.load(Tag::posts).await?;
    }
    Ok(json!({ "data": tag_json(&tag) }))
}

fn parse_resource(request: &Request, name: &str) -> laravel::Result<moox_api::ListQuery> {
    let definition = definition();
    let resource = definition
        .resources
        .iter()
        .find(|resource| resource.name == name)
        .ok_or_else(|| laravel::abort(404))?;
    moox_api::parse_list(resource, request)
}

fn request_wants_include(request: &Request, name: &str) -> bool {
    request
        .uri()
        .query()
        .unwrap_or_default()
        .split('&')
        .any(|pair| {
            pair == format!("include={name}")
                || pair.starts_with(&format!("include={name},"))
                || pair.contains(&format!(",{name}"))
        })
}

fn post_json(post: &Post) -> Value {
    let mut value = json!({
        "id": post.id,
        "title": post.title,
        "slug": post.slug,
        "body": post.body,
        "published_at": post.published_at,
        "created_at": post.created_at,
        "updated_at": post.updated_at
    });
    if post.tags.is_loaded() {
        value["tags"] = json!(
            post.tags
                .iter()
                .map(|tag| json!({
                    "id": tag.id,
                    "name": tag.name,
                    "slug": tag.slug,
                    "created_at": tag.created_at,
                    "updated_at": tag.updated_at
                }))
                .collect::<Vec<_>>()
        );
    }
    value
}

fn tag_json(tag: &Tag) -> Value {
    let mut value = json!({
        "id": tag.id,
        "name": tag.name,
        "slug": tag.slug,
        "created_at": tag.created_at,
        "updated_at": tag.updated_at
    });
    if tag.posts.is_loaded() {
        value["posts"] = json!(
            tag.posts
                .iter()
                .map(|post| json!({
                    "id": post.id,
                    "title": post.title,
                    "slug": post.slug,
                    "body": post.body,
                    "published_at": post.published_at,
                    "created_at": post.created_at,
                    "updated_at": post.updated_at
                }))
                .collect::<Vec<_>>()
        );
    }
    value
}

fn list_json(
    data: Vec<Value>,
    current_page: u64,
    last_page: u64,
    per_page: u64,
    total: u64,
) -> Value {
    json!({
        "data": data,
        "meta": {
            "current_page": current_page,
            "last_page": last_page,
            "per_page": per_page,
            "total": total
        }
    })
}

fn value_string(value: &spatie_query_builder::Value) -> String {
    match value {
        spatie_query_builder::Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

fn query_error(error: spatie_query_builder::Error) -> laravel::Error {
    laravel::Error::msg(error.to_string())
}
