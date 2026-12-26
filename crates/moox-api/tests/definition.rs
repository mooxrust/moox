use moox_api::{
    ApiKind, Definition, Field, FieldKind, Permission, Resource, claimed_paths, register,
};

fn resource(name: &'static str) -> Resource {
    Resource::new(name, ApiKind::Admin, Permission::new("admin"))
        .field(Field::visible("title", FieldKind::String))
        .field(Field::hidden("tenant_id", FieldKind::String))
        .sort("title")
        .filter("title", "title")
        .search(&["title"])
}

#[test]
fn hidden_fields_cannot_be_filtered_sorted_or_searched() {
    let visible = resource("posts");
    assert!(visible.allows_filter("title"));
    assert!(visible.allows_filter("search"));
    assert!(visible.allows_sort("title"));
    assert!(!visible.allows_filter("tenant_id"));
    assert!(!visible.allows_sort("tenant_id"));

    let hidden_search = Resource::new("posts", ApiKind::Admin, Permission::new("admin"))
        .field(Field::visible("title", FieldKind::String))
        .field(Field::hidden("tenant_id", FieldKind::String))
        .search(&["title", "tenant_id"]);
    assert!(!hidden_search.allows_filter("search"));
}

#[test]
fn two_definitions_cannot_claim_the_same_path() {
    register(Definition::new("alpha").resource(resource("posts")));
    register(Definition::new("beta").endpoint(moox_api::Endpoint {
        name: "posts",
        path: "/api/admin/v1/alpha/posts",
        api: ApiKind::Admin,
        permission: Permission::new("admin"),
        preview: false,
        handler: std::sync::Arc::new(|_| Box::pin(async { Err(laravel::abort(404)) })),
    }));
    let error = claimed_paths().expect_err("duplicate path");
    assert!(
        error
            .to_string()
            .contains("two crates claim the same API path")
    );
}
