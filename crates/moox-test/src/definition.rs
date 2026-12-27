use std::sync::{Arc, OnceLock};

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
        .field(Field::visible("published_at", FieldKind::Timestamp).nullable())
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
    let resource = registered_resource("posts")?;
    let query = moox_api::parse_list(&resource, &request)?;
    let builder = QueryBuilder::new(Post::query(), query.builder)
        .allowed_filters(post_filters(&resource)?)
        .allowed_sorts(resource.sorts.iter().copied())
        .default_sort(resource.default_order)
        .allowed_includes(post_includes(&resource)?);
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
    let resource = registered_resource("posts")?;
    moox_api::parse_show(&resource, &request)?;
    let builder = QueryBuilderRequest::from_request(&request).map_err(query_error)?;
    let post = QueryBuilder::new(Post::query().filter(Post::id.eq(id)), builder)
        .allowed_includes(post_includes(&resource)?)
        .first()
        .await
        .map_err(query_error)?
        .ok_or_else(|| laravel::abort(404))?;
    Ok(json!({ "data": post_json(&post) }))
}

async fn list_tags(request: Request) -> laravel::Result<Value> {
    let resource = registered_resource("tags")?;
    let query = moox_api::parse_list(&resource, &request)?;
    let builder = QueryBuilder::new(Tag::query(), query.builder)
        .allowed_filters(tag_filters(&resource)?)
        .allowed_sorts(resource.sorts.iter().copied())
        .default_sort(resource.default_order)
        .allowed_includes(tag_includes(&resource)?);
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
    let resource = registered_resource("tags")?;
    moox_api::parse_show(&resource, &request)?;
    let builder = QueryBuilderRequest::from_request(&request).map_err(query_error)?;
    let tag = QueryBuilder::new(Tag::query().filter(Tag::id.eq(id)), builder)
        .allowed_includes(tag_includes(&resource)?)
        .first()
        .await
        .map_err(query_error)?
        .ok_or_else(|| laravel::abort(404))?;
    Ok(json!({ "data": tag_json(&tag) }))
}

fn registered_resource(name: &str) -> laravel::Result<Resource> {
    static DEFINITION: OnceLock<Definition> = OnceLock::new();
    DEFINITION
        .get_or_init(definition)
        .resources
        .iter()
        .find(|resource| resource.name == name)
        .cloned()
        .ok_or_else(|| laravel::abort(404))
}

fn post_filters(resource: &Resource) -> laravel::Result<Vec<AllowedFilter<Post>>> {
    let mut filters = Vec::new();
    for filter in &resource.filters {
        filters.push(match filter.name {
            "title" => AllowedFilter::partial("title", Post::title),
            "slug" => AllowedFilter::exact("slug").internal_name("slug"),
            name => {
                return Err(laravel::Error::msg(format!(
                    "posts cannot apply filter {name}"
                )));
            }
        });
    }
    if !resource.search.fields.is_empty() {
        filters.push(
            AllowedFilter::callback("search", |query, value| {
                let term = value_string(value);
                Ok(query.filter(
                    Post::title.contains(&term)
                        | Post::slug.contains(&term)
                        | Post::body.contains(&term),
                ))
            })
            .delimiter(""),
        );
    }
    Ok(filters)
}

fn tag_filters(resource: &Resource) -> laravel::Result<Vec<AllowedFilter<Tag>>> {
    let mut filters = Vec::new();
    for filter in &resource.filters {
        filters.push(match filter.name {
            "name" => AllowedFilter::partial("name", Tag::name),
            "slug" => AllowedFilter::exact("slug").internal_name("slug"),
            name => {
                return Err(laravel::Error::msg(format!(
                    "tags cannot apply filter {name}"
                )));
            }
        });
    }
    if !resource.search.fields.is_empty() {
        filters.push(
            AllowedFilter::callback("search", |query, value| {
                let term = value_string(value);
                Ok(query.filter(Tag::name.contains(&term) | Tag::slug.contains(&term)))
            })
            .delimiter(""),
        );
    }
    Ok(filters)
}

fn post_includes(resource: &Resource) -> laravel::Result<Vec<AllowedInclude<Post>>> {
    resource
        .includes
        .iter()
        .map(|include| match include.name {
            "tags" => Ok(AllowedInclude::callback("tags", |query| {
                Ok(query.with(Post::tags))
            })),
            name => Err(laravel::Error::msg(format!("posts cannot include {name}"))),
        })
        .collect()
}

fn tag_includes(resource: &Resource) -> laravel::Result<Vec<AllowedInclude<Tag>>> {
    resource
        .includes
        .iter()
        .map(|include| match include.name {
            "posts" => Ok(AllowedInclude::callback("posts", |query| {
                Ok(query.with(Tag::posts))
            })),
            name => Err(laravel::Error::msg(format!("tags cannot include {name}"))),
        })
        .collect()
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
        spatie_query_builder::Value::Array(items) => {
            items.iter().map(value_string).collect::<Vec<_>>().join(",")
        }
        other => other.to_string(),
    }
}

fn query_error(error: spatie_query_builder::Error) -> laravel::Error {
    match error {
        spatie_query_builder::Error::Framework(error) => error,
        _ => laravel::abort(422),
    }
}
