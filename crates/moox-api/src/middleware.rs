use laravel::http::{HeaderValue, Middleware, Next, Request, Response, header};

pub struct ExpectJson;

impl Middleware for ExpectJson {
    async fn handle(&self, mut request: Request, next: Next) -> laravel::Result<Response> {
        request
            .headers_mut()
            .insert(header::ACCEPT, HeaderValue::from_static("application/json"));
        Ok(next.run(request).await)
    }
}
