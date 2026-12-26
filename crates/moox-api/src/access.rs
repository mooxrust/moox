use async_trait::async_trait;
use laravel::http::Request;

#[derive(Clone, Debug)]
pub struct Admission {
    pub actor_id: i64,
    pub tenant_id: Option<String>,
    pub requires_tenant: bool,
}

#[async_trait]
pub trait Access: Send + Sync {
    async fn admit(&self, request: &Request) -> laravel::Result<Admission>;
}

pub struct ClosedAccess;

#[async_trait]
impl Access for ClosedAccess {
    async fn admit(&self, _request: &Request) -> laravel::Result<Admission> {
        Err(laravel::abort(401))
    }
}
