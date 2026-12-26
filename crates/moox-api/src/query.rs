use laravel::http::Request;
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
    let config = spatie_query_builder::Config::default();
    for name in builder.filters(&config).keys() {
        if !resource.allows_filter(name) {
            return Err(laravel::abort(422));
        }
    }
    for name in builder.sorts(&config) {
        if !resource.allows_sort(&name) {
            return Err(laravel::abort(422));
        }
    }
    for name in builder.includes(&config) {
        if !resource.allows_include(&name) {
            return Err(laravel::abort(422));
        }
    }
    let page = query_u64(request, "page").unwrap_or(1);
    if page == 0 {
        return Err(laravel::abort(422));
    }
    let per_page = query_u64(request, "per_page").unwrap_or(resource.default_page_size);
    if per_page == 0 || per_page > resource.max_page_size {
        return Err(laravel::abort(422));
    }
    Ok(ListQuery {
        page,
        per_page,
        builder,
    })
}

fn query_u64(request: &Request, key: &str) -> Option<u64> {
    request
        .uri()
        .query()
        .unwrap_or_default()
        .split('&')
        .find_map(|pair| {
            let (name, value) = pair.split_once('=')?;
            (name == key).then(|| value.parse().ok()).flatten()
        })
}

fn query_error(error: spatie_query_builder::Error) -> laravel::Error {
    laravel::Error::msg(error.to_string())
}
