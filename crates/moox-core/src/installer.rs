use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, PoisonError};

pub trait InstallStep: Send + Sync {
    fn name(&self) -> &'static str;
    fn priority(&self) -> i32;
    fn install(&self) -> Pin<Box<dyn Future<Output = laravel::Result<()>> + Send + '_>>;
}

#[derive(Default)]
pub struct InstallerRegistry {
    steps: Mutex<Vec<Arc<dyn InstallStep>>>,
}

impl InstallerRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&self, step: Arc<dyn InstallStep>) {
        let mut steps = self.steps.lock().unwrap_or_else(PoisonError::into_inner);
        steps.retain(|existing| existing.name() != step.name());
        steps.push(step);
        steps.sort_by(|left, right| {
            left.priority()
                .cmp(&right.priority())
                .then_with(|| left.name().cmp(right.name()))
        });
    }

    pub fn names(&self) -> Vec<&'static str> {
        self.steps
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .map(|step| step.name())
            .collect()
    }

    pub async fn run(
        &self,
        only: &[String],
        skip: &[String],
    ) -> laravel::Result<Vec<&'static str>> {
        let steps = self
            .steps
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let mut ran = Vec::new();
        for step in steps {
            if !only.is_empty() && !only.iter().any(|name| name == step.name()) {
                continue;
            }
            if skip.iter().any(|name| name == step.name()) {
                continue;
            }
            step.install().await?;
            ran.push(step.name());
        }
        Ok(ran)
    }
}
