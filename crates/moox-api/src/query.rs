use laravel::http::Request;
use laravel::validation::InvalidInput;
use spatie_query_builder::QueryBuilderRequest;

use crate::definition::Resource;

#[derive(Clone)]
pub struct ListQuery {
    pub page: u64,
    pub per_page: u64,
    pub builder: QueryBuilderRequest,
}

pub fn parse_list(resource: &Resource, request: &Request) -> laravel::Result<ListQuery> {
    let builder = QueryBuilderRequest::from_request(request).map_err(query_error)?;
    reject_unknown(resource, &builder)?;
    reject_nested_filters(&builder)?;
    let page = query_u64(request, "page")?.unwrap_or(1);
    if page == 0 {
        return Err(invalid("page", "The page must be at least 1."));
    }
    let per_page = query_u64(request, "per_page")?.unwrap_or(resource.default_page_size);
    if per_page == 0 || per_page > resource.max_page_size {
        return Err(invalid(
            "per_page",
            "The per_page value is outside the allowed range.",
        ));
    }
    if (page - 1).checked_mul(per_page).is_none() {
        return Err(invalid("page", "The page offset is too large."));
    }
    Ok(ListQuery {
        page,
        per_page,
        builder,
    })
}

pub fn parse_show(resource: &Resource, request: &Request) -> laravel::Result<()> {
    let builder = QueryBuilderRequest::from_request(request).map_err(query_error)?;
    let config = spatie_query_builder::Config::default();
    if let Some(name) = builder.filters(&config).keys().next() {
        return Err(invalid(
            &format!("filter[{name}]"),
            "A record accepts include only.",
        ));
    }
    if !builder.sorts(&config).is_empty() {
        return Err(invalid("sort", "A record accepts include only."));
    }
    if query_present(request, "page") {
        return Err(invalid("page", "A record accepts include only."));
    }
    if query_present(request, "per_page") {
        return Err(invalid("per_page", "A record accepts include only."));
    }
    for name in builder.includes(&config) {
        if !resource.allows_include(&name) {
            return Err(invalid("include", "This include is not allowed."));
        }
    }
    Ok(())
}

fn reject_nested_filters(builder: &QueryBuilderRequest) -> laravel::Result<()> {
    let config = spatie_query_builder::Config::default();
    for (name, value) in builder.filters(&config) {
        if nested_filter(&value) {
            return Err(invalid(
                &format!("filter[{name}]"),
                "Nested filters are not allowed.",
            ));
        }
    }
    Ok(())
}

fn nested_filter(value: &serde_json::Value) -> bool {
    value.is_object()
        || value
            .as_array()
            .is_some_and(|items| items.iter().any(nested_filter))
}

fn reject_unknown(resource: &Resource, builder: &QueryBuilderRequest) -> laravel::Result<()> {
    let config = spatie_query_builder::Config::default();
    for name in builder.filters(&config).keys() {
        if !resource.allows_filter(name) {
            return Err(invalid(
                &format!("filter[{name}]"),
                "This filter is not allowed.",
            ));
        }
    }
    for name in builder.sorts(&config) {
        if !resource.allows_sort(&name) {
            return Err(invalid("sort", "This sort is not allowed."));
        }
    }
    for name in builder.includes(&config) {
        if !resource.allows_include(&name) {
            return Err(invalid("include", "This include is not allowed."));
        }
    }
    Ok(())
}

fn query_u64(request: &Request, key: &str) -> laravel::Result<Option<u64>> {
    let Some(value) = query_value(request, key) else {
        return Ok(None);
    };
    value
        .parse()
        .map(Some)
        .map_err(|_| invalid(key, "The value must be an integer."))
}

fn query_present(request: &Request, key: &str) -> bool {
    query_value(request, key).is_some()
}

fn query_value<'a>(request: &'a Request, key: &str) -> Option<&'a str> {
    request
        .uri()
        .query()
        .unwrap_or_default()
        .split('&')
        .find_map(|pair| {
            let (name, value) = pair.split_once('=')?;
            (name == key).then_some(value)
        })
}

fn query_error(error: spatie_query_builder::Error) -> laravel::Error {
    match error {
        spatie_query_builder::Error::Framework(error) => error,
        _ => invalid("query", "The query is invalid."),
    }
}

fn invalid(field: &str, message: &str) -> laravel::Error {
    InvalidInput::new().with(field, message).into()
}
