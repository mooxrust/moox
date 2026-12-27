use moox_api::{
    ApiKind, Definition, Endpoint, Field, FieldKind, FormField, FormFieldType, FormGroup, FormUi,
    Permission, Registry, Resource, Rule,
};

fn resource(name: &'static str) -> Resource {
    Resource::new(name, ApiKind::Admin, Permission::new("admin"))
        .field(Field::locked("id", FieldKind::Integer))
        .field(Field::visible("title", FieldKind::String))
        .field(Field::hidden("tenant_id", FieldKind::String))
        .sort("id")
        .sort("title")
        .filter("title", "title")
        .search(&["title"])
        .default_order("id")
}

#[test]
fn hidden_fields_cannot_be_filtered_sorted_or_searched() {
    let visible = resource("posts");
    assert!(visible.allows_filter("title"));
    assert!(visible.allows_filter("search"));
    assert!(visible.allows_sort("title"));
    assert!(visible.allows_sort("id"));
    assert!(!visible.allows_filter("tenant_id"));
    assert!(!visible.allows_sort("tenant_id"));

    let hidden_search = Resource::new("posts", ApiKind::Admin, Permission::new("admin"))
        .field(Field::visible("title", FieldKind::String))
        .field(Field::hidden("tenant_id", FieldKind::String))
        .search(&["title", "tenant_id"]);
    assert!(!hidden_search.allows_filter("search"));
}

#[test]
fn a_definition_rejects_hidden_columns_and_unknown_includes() {
    let hidden_column = resource("posts").list_ui(moox_api::ListUi {
        title: "Posts",
        description: "",
        actions: Vec::new(),
        search: true,
        filters: vec!["title"],
        views: vec!["table"],
        columns: vec![moox_api::Column {
            field: "tenant_id",
            label: "Tenant",
        }],
        row_actions: Vec::new(),
        pagination: true,
        empty: moox_api::EmptyState {
            title: "No posts",
            description: "",
        },
    });
    assert!(hidden_column.validate().is_err());
    let unknown_include = Definition::new("test").resource(resource("posts").include("missing"));
    assert!(unknown_include.validate().is_err());
    assert!(
        Definition::new("test")
            .resource(resource("posts"))
            .validate()
            .is_ok()
    );
}

#[test]
fn two_definitions_cannot_claim_the_same_path() {
    let registry = Registry::default();
    registry.add(Definition::new("alpha").resource(resource("posts")));
    registry.add(Definition::new("beta").endpoint(moox_api::Endpoint {
        name: "posts",
        path: "/api/admin/v1/alpha/posts",
        api: ApiKind::Admin,
        permission: Permission::new("admin"),
        preview: false,
        handler: std::sync::Arc::new(|_| Box::pin(async { Err(laravel::abort(404)) })),
    }));
    let error = registry.claimed_paths().expect_err("duplicate path");
    assert!(
        error
            .to_string()
            .contains("two crates claim the same API path")
    );
}

#[test]
fn two_definitions_cannot_claim_the_same_area() {
    let registry = Registry::default();
    registry.add(Definition::new("users").resource(resource("accounts")));
    registry.add(Definition::new("users").resource(resource("profiles")));
    let error = registry.claimed_paths().expect_err("duplicate area");
    assert!(
        error
            .to_string()
            .contains("two crates claim the same API area users")
    );
}

#[test]
fn writable_fields_need_a_form_and_locked_fields_stay_closed() {
    let writable_without_form = resource("posts")
        .field(moox_api::Field::visible("body", moox_api::FieldKind::String).writable());
    assert!(writable_without_form.validate().is_err());
    let locked_write = resource("posts")
        .field(moox_api::Field::locked("created_at", moox_api::FieldKind::Timestamp).writable());
    assert!(locked_write.validate().is_err());
    let unique_without_handler = resource("posts")
        .field(Field::visible("slug", FieldKind::String).writable())
        .form(form("slug", FormFieldType::Text, Rule::Unique));
    assert!(unique_without_handler.validate().is_err());
    let mismatched_type = resource("posts")
        .field(Field::visible("published_at", FieldKind::Timestamp).writable())
        .form(form("published_at", FormFieldType::Text, Rule::Required));
    assert!(mismatched_type.validate().is_err());
}

fn form(field: &'static str, kind: FormFieldType, rule: Rule) -> FormUi {
    FormUi {
        title: "Post",
        back: "Posts",
        groups: vec![FormGroup {
            title: "Content",
            fields: vec![FormField::new(field, kind, "Field").rule(rule)],
        }],
        save: "Save",
        cancel: "Cancel",
    }
}

#[test]
fn preview_resources_and_endpoints_are_marked_in_openapi() {
    let definition = Definition::new("test")
        .resource(resource("posts").preview())
        .endpoint(Endpoint {
            name: "status",
            path: "/api/admin/v1/test/status",
            api: ApiKind::Admin,
            permission: Permission::new("admin"),
            preview: true,
            handler: std::sync::Arc::new(|_| Box::pin(async { Err(laravel::abort(404)) })),
        });
    let document = moox_api::openapi_document(&[definition]);
    assert_eq!(
        document["paths"]["/api/admin/v1/test/posts"]["get"]["x-moox-preview"],
        true
    );
    assert_eq!(
        document["paths"]["/api/admin/v1/test/posts/{id}"]["get"]["x-moox-preview"],
        true
    );
    assert_eq!(
        document["paths"]["/api/admin/v1/test/status"]["get"]["x-moox-preview"],
        true
    );
}
