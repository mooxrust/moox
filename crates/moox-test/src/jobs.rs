use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use laravel::console::{clap, command};
use laravel::queue::{self, Queueable, job};
use laravel::time::ToSpan;

fn micros() -> laravel::Result<u64> {
    Ok(SystemTime::now()
        .duration_since(UNIX_EPOCH)?
        .as_micros()
        .try_into()?)
}

#[derive(Queueable)]
struct Measure {
    sequence: u32,
    sent_us: u64,
    work_ms: u16,
}

#[job(name = "moox-test.measure", tries = 1)]
impl Measure {
    async fn handle(self) -> laravel::Result<()> {
        let started = micros()?;
        if self.work_ms != 0 {
            laravel::task::sleep(i64::from(self.work_ms).milliseconds()).await;
        }
        println!(
            "MOOX_SAMPLE {} {} {} {}",
            self.sequence,
            self.sent_us,
            started,
            micros()?
        );
        Ok(())
    }
}

#[derive(Queueable)]
struct RenderPreview {
    post_id: u32,
}

#[job(name = "moox-test.render-preview")]
impl RenderPreview {
    async fn handle(self) {
        laravel::task::sleep((100 + i64::from(self.post_id % 5) * 100).milliseconds()).await;
    }
}

#[derive(Queueable)]
struct PublishPost {
    post_id: u32,
}

#[job(name = "moox-test.publish-post", tries = 1)]
impl PublishPost {
    async fn handle(self) -> laravel::Result<()> {
        if self.post_id.is_multiple_of(4) {
            return Err(laravel::Error::msg("Test post is missing a title"));
        }
        if self.post_id.is_multiple_of(3) {
            return Err(laravel::Error::msg("Test author is unavailable"));
        }
        laravel::task::sleep(20.milliseconds()).await;
        Ok(())
    }
}

#[derive(Clone, clap::ValueEnum)]
enum Profile {
    Low,
    Sustained,
    Burst,
    Seed,
}

#[command("moox-test:dispatch")]
async fn dispatch(
    #[arg(value_enum)] profile: Profile,
    count: u32,
    #[arg(long)] work_ms: u16,
    #[arg(long)] interval_ms: u32,
    #[arg(long)] burst_size: u32,
) -> laravel::Result<()> {
    if !(1..=1_000_000).contains(&count) || burst_size == 0 {
        return Err(laravel::Error::msg("Invalid test load"));
    }
    let size = match profile {
        Profile::Low => 1,
        Profile::Sustained => count,
        Profile::Burst => burst_size,
        Profile::Seed => return seed(count).await,
    };
    let start = Instant::now();
    for first in (0..count).step_by(usize::try_from(size)?) {
        let target = Duration::from_millis(u64::from(first / size) * u64::from(interval_ms));
        if let Some(wait) = target.checked_sub(start.elapsed()) {
            laravel::task::sleep(i64::try_from(wait.as_micros())?.microseconds()).await;
        }
        let limit = count.min(first.saturating_add(size));
        for offset in (first..limit).step_by(250) {
            let end = limit.min(offset + 250);
            let sent_us = micros()?;
            queue::bulk((offset..end).map(|sequence| Measure {
                sequence,
                sent_us,
                work_ms,
            }))
            .on_queue("default")
            .await?;
            moox_jobs::observe_confirmed_dispatch_total("default", u64::from(end)).await?;
        }
    }
    Ok(())
}

async fn seed(count: u32) -> laravel::Result<()> {
    for post_id in 1..=count {
        match post_id % 3 {
            0 => {
                RenderPreview { post_id }
                    .dispatch()
                    .on_queue("previews")
                    .await?;
            }
            1 => {
                PublishPost {
                    post_id: post_id.div_ceil(3),
                }
                .dispatch()
                .on_queue("publishing")
                .await?;
            }
            _ => {
                Measure {
                    sequence: post_id,
                    sent_us: micros()?,
                    work_ms: 50,
                }
                .dispatch()
                .on_queue("default")
                .delay(15.seconds())
                .await?;
            }
        }
    }
    Ok(())
}
