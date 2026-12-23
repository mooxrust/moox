use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::status::{QueueRow, Totals};
use crate::store::{self, MinuteRow};

pub fn minute(now: i64) -> i64 {
    now - now.rem_euclid(60)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    #[default]
    Unknown,
    Estimated,
    Measured,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Rates {
    pub incoming: Option<f64>,
    pub processed: f64,
    pub failed: f64,
    pub source: Source,
}

#[derive(Default, Clone, Debug, Serialize, Deserialize)]
struct Durations {
    count: u64,
    sum: u64,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    histogram: BTreeMap<u64, u64>,
}

impl Durations {
    fn add(&mut self, ms: u64, detailed: bool) {
        self.count += 1;
        self.sum += ms;
        if detailed {
            let width = 1 << ms.max(1).ilog2().saturating_sub(3);
            *self
                .histogram
                .entry(ms.next_multiple_of(width))
                .or_default() += 1;
        }
    }

    fn merge(&mut self, other: &Self) {
        self.sum += other.sum;
        self.count += other.count;
        for (ms, count) in &other.histogram {
            *self.histogram.entry(*ms).or_default() += count;
        }
    }

    fn average(&self) -> Option<u64> {
        self.sum.checked_div(self.count)
    }

    fn p95(&self) -> Option<u64> {
        let target = (self.count * 95).div_ceil(100);
        let mut seen = 0;
        self.histogram.iter().find_map(|(ms, count)| {
            seen += count;
            (seen >= target).then_some(*ms)
        })
    }
}

#[derive(Default, Clone, Debug, Serialize, Deserialize)]
pub struct Bucket {
    processed: u64,
    failed: u64,
    durations: Durations,
    incoming: i64,
    source: Option<Source>,
    backlog: Option<u64>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    classes: BTreeMap<String, Durations>,
}

impl Bucket {
    pub fn record(&mut self, outcome: &str, ms: u64, name: Option<&str>) {
        self.processed += u64::from(!matches!(outcome, "retrying" | "released" | "other"));
        self.failed += u64::from(outcome == "failed");
        self.durations.add(ms, name.is_some());
        if let Some(name) = name {
            let key = if self.classes.len() >= 128 && !self.classes.contains_key(name) {
                "Other"
            } else {
                name
            };
            self.classes
                .entry(key.to_owned())
                .or_default()
                .add(ms, true);
        }
    }

    fn combine_source(&mut self, source: Source) {
        self.source = Some(match (self.source, source) {
            (None, value) | (Some(Source::Unknown), value) => value,
            (value, Source::Unknown) => value.unwrap_or(Source::Unknown),
            (Some(Source::Measured), Source::Measured) => Source::Measured,
            _ => Source::Estimated,
        });
    }

    fn merge(&mut self, other: &Self) {
        self.merge_events(other);
        self.incoming += other.incoming;
        if let Some(source) = other.source {
            self.combine_source(source);
        }
        if other.backlog.is_some() {
            self.backlog = other.backlog;
        }
    }

    fn merge_events(&mut self, other: &Self) {
        self.processed += other.processed;
        self.failed += other.failed;
        self.durations.merge(&other.durations);
        self.merge_classes(other);
    }

    fn apply_sample(&mut self, sample: &Self) {
        self.incoming = sample.incoming;
        self.source = sample.source;
        self.backlog = sample.backlog;
    }

    fn merge_classes(&mut self, other: &Self) {
        for (name, duration) in &other.classes {
            self.classes
                .entry(name.clone())
                .or_default()
                .merge(duration);
        }
    }

    fn incoming(&self) -> Option<u64> {
        (self.source? != Source::Unknown).then_some(self.incoming.max(0) as u64)
    }
}

pub type Minutes = BTreeMap<(i64, String), Bucket>;

#[derive(Default)]
pub struct Sampler {
    pub(crate) window: tokio::sync::Mutex<Window>,
}

#[derive(Default)]
pub struct Window {
    rows: Minutes,
    dirty: BTreeSet<(i64, String)>,
    previous: BTreeMap<String, SampleMark>,
}

#[derive(Clone, Copy)]
struct SampleMark {
    at: i64,
    stock: u64,
    confirmed: Option<u64>,
    minute: i64,
    processed: u64,
}

impl Window {
    pub async fn reload(&mut self, now: i64, connection: &str) -> laravel::Result<()> {
        self.rows = read(minute(now) - 3540, connection).await?;
        Ok(())
    }

    pub fn sample(&mut self, now: i64, rows: &mut [QueueRow], confirmed: BTreeMap<String, u64>) {
        let at = minute(now);
        for row in rows {
            let key = (at, row.queue.clone());
            self.dirty.insert(key.clone());
            let processed = self.processed_in_minute(at, &row.queue);
            let Some(stock) = row.stock() else {
                self.previous.remove(&row.queue);
                let bucket = self.rows.entry(key).or_default();
                bucket.backlog = row.pending;
                bucket.combine_source(Source::Unknown);
                continue;
            };
            let counter = confirmed.get(&row.queue).copied();
            let previous = self.previous.insert(
                row.queue.clone(),
                SampleMark {
                    at: now,
                    stock,
                    confirmed: counter,
                    minute: at,
                    processed,
                },
            );
            let recent = previous.filter(|mark| now - mark.at <= 10);
            let measured = recent.and_then(|mark| confirmed_delta(counter, mark.confirmed));
            let estimated = recent.filter(|_| measured.is_none()).map(|mark| {
                let out = if mark.minute == at {
                    processed.saturating_sub(mark.processed)
                } else {
                    self.processed_in_minute(mark.minute, &row.queue)
                        .saturating_sub(mark.processed)
                        + processed
                };
                stock as i64 - mark.stock as i64 + out as i64
            });
            let bucket = self.rows.entry(key).or_default();
            bucket.backlog = row.pending;
            if let Some(delta) = measured {
                bucket.incoming += delta as i64;
                bucket.combine_source(Source::Measured);
            } else if let Some(delta) = estimated {
                bucket.incoming += delta;
                bucket.combine_source(Source::Estimated);
            } else if previous.is_some() || processed > 0 {
                bucket.combine_source(Source::Unknown);
            }
            if previous.is_some_and(|mark| mark.minute != at && now - mark.at > 5) {
                bucket.combine_source(Source::Unknown);
            }
        }
        self.rows.retain(|(time, _), _| *time > at - 3600);
        self.dirty.retain(|key| self.rows.contains_key(key));
    }

    fn processed_in_minute(&self, at: i64, queue: &str) -> u64 {
        self.rows
            .get(&(at, queue.to_owned()))
            .map(|bucket| bucket.processed)
            .unwrap_or_default()
    }

    pub async fn persist_samples(&mut self, connection: &str) -> laravel::Result<()> {
        let rows = encode_dirty(&self.dirty, &self.rows, connection)?;
        store::merge_minutes(&rows, merge_sample_payload).await?;
        self.dirty.clear();
        Ok(())
    }

    pub fn summarize(&self, now: i64, totals: &mut Totals, queues: &mut [QueueRow]) {
        let mut hour = Bucket::default();
        let mut recent = BTreeMap::<&str, (i64, Bucket)>::new();
        for ((at, name), value) in &self.rows {
            hour.merge(value);
            if *at > minute(now) - 900 {
                recent
                    .entry(name)
                    .or_insert_with(|| (*at, Bucket::default()))
                    .1
                    .merge(value);
            }
        }
        totals.processed = Some(hour.processed);
        totals.failed = Some(hour.failed);
        totals.avg_ms = hour.durations.average();
        for queue in queues {
            if let Some((first, bucket)) = recent.get(queue.queue.as_str()) {
                let minutes = ((now - first) as f64 / 60.0).max(1.0);
                queue.rates = Some(Rates {
                    incoming: bucket.incoming().map(|n| n as f64 / minutes),
                    processed: bucket.processed as f64 / minutes,
                    failed: bucket.failed as f64 / minutes,
                    source: bucket.source.unwrap_or_default(),
                });
            }
        }
    }
}

pub async fn persist_events(connection: &str, minutes: Minutes) -> laravel::Result<()> {
    let rows = minutes
        .into_iter()
        .map(|((at, queue), bucket)| {
            Ok(MinuteRow {
                at,
                connection: connection.to_owned(),
                queue,
                payload: serde_json::to_string(&bucket).map_err(encode_error)?,
            })
        })
        .collect::<laravel::Result<Vec<_>>>()?;
    store::merge_minutes(&rows, merge_event_payload).await
}

fn encode_dirty(
    dirty: &BTreeSet<(i64, String)>,
    rows: &Minutes,
    connection: &str,
) -> laravel::Result<Vec<MinuteRow>> {
    dirty
        .iter()
        .map(|key| {
            Ok(MinuteRow {
                at: key.0,
                connection: connection.to_owned(),
                queue: key.1.clone(),
                payload: serde_json::to_string(&rows[key]).map_err(encode_error)?,
            })
        })
        .collect()
}

fn merge_event_payload(current: Option<&str>, delta: &str) -> laravel::Result<String> {
    let mut bucket = decode_bucket(current)?;
    bucket.merge_events(&decode_bucket(Some(delta))?);
    serde_json::to_string(&bucket).map_err(encode_error)
}

fn merge_sample_payload(current: Option<&str>, sample: &str) -> laravel::Result<String> {
    let mut bucket = decode_bucket(current)?;
    bucket.apply_sample(&decode_bucket(Some(sample))?);
    serde_json::to_string(&bucket).map_err(encode_error)
}

fn decode_bucket(payload: Option<&str>) -> laravel::Result<Bucket> {
    match payload {
        None | Some("") | Some("{}") => Ok(Bucket::default()),
        Some(payload) => serde_json::from_str(payload).map_err(encode_error),
    }
}

fn confirmed_delta(current: Option<u64>, prior: Option<u64>) -> Option<u64> {
    match (current, prior) {
        (Some(current), Some(prior)) if current >= prior => Some(current - prior),
        (Some(current), Some(_)) => Some(current),
        _ => None,
    }
}

fn encode_error(error: serde_json::Error) -> laravel::Error {
    laravel::Error::msg(error.to_string())
}

async fn read(since: i64, connection: &str) -> laravel::Result<Minutes> {
    store::minutes(since)
        .await?
        .into_iter()
        .filter(|row| row.connection == connection)
        .map(|row| {
            Ok((
                (row.at, row.queue),
                serde_json::from_str(&row.payload).map_err(encode_error)?,
            ))
        })
        .collect()
}

#[derive(Serialize)]
pub struct Class {
    name: String,
    count: u64,
    avg_ms: u64,
    p95_ms: u64,
}

pub async fn classes(now: i64, connection: &str) -> laravel::Result<Vec<Class>> {
    let mut aggregate = Bucket::default();
    for value in read(minute(now) - 3540, connection).await?.values() {
        aggregate.merge_classes(value);
    }
    let mut classes: Vec<_> = aggregate
        .classes
        .into_iter()
        .map(|(name, durations)| Class {
            name,
            count: durations.count,
            avg_ms: durations.average().unwrap_or_default(),
            p95_ms: durations.p95().unwrap_or_default(),
        })
        .collect();
    classes.sort_by_key(|class| std::cmp::Reverse(class.count));
    Ok(classes)
}

#[derive(Clone, Serialize)]
pub struct History {
    step: i64,
    points: Vec<Point>,
}

#[derive(Clone, Serialize)]
struct Point {
    at: i64,
    incoming: Option<u64>,
    processed: u64,
    failed: u64,
    backlog: Option<u64>,
    source: Source,
    avg_ms: Option<u64>,
    p95_ms: Option<u64>,
}

pub async fn history(
    now: i64,
    connection: &str,
    minutes: i64,
    detailed: bool,
) -> laravel::Result<History> {
    let step = match minutes {
        15 | 60 => 60,
        360 => 180,
        1440 => 600,
        _ => 3600,
    };
    let since = minute(now) - (minutes - 1) * 60;
    let rows = read(since, connection).await?;
    let mut intervals = BTreeMap::<i64, Bucket>::new();
    let mut last = BTreeMap::new();
    for ((at, _), value) in rows {
        let start = since + (at - since) / step * step;
        let bucket = intervals.entry(start).or_default();
        bucket.merge(&value);
        if last.insert(start, at) != Some(at) {
            bucket.backlog = Some(0);
        }
        bucket.backlog = bucket.backlog.zip(value.backlog).map(|(a, b)| a + b);
    }
    let points = intervals
        .into_iter()
        .map(|(at, bucket)| Point {
            at,
            incoming: bucket.incoming(),
            processed: bucket.processed,
            failed: bucket.failed,
            backlog: bucket.backlog,
            source: bucket.source.unwrap_or_default(),
            avg_ms: bucket.durations.average(),
            p95_ms: detailed.then(|| bucket.durations.p95()).flatten(),
        })
        .collect();
    Ok(History { step, points })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retries_are_attempts_not_departures() {
        let mut bucket = Bucket::default();
        for outcome in ["retrying", "released", "failed", "succeeded"] {
            bucket.record(outcome, 10, None);
        }
        assert_eq!(
            (bucket.processed, bucket.failed, bucket.durations.count),
            (2, 1, 4)
        );
        assert_eq!(bucket.durations.p95(), None);
        assert!(bucket.classes.is_empty());
    }

    #[test]
    fn percentile_merges_distributions_not_averages() {
        let mut values = Durations::default();
        let mut slow = Durations::default();
        for _ in 0..99 {
            values.add(2, true);
        }
        slow.add(800, true);
        values.merge(&slow);
        assert_eq!(values.p95(), Some(2));
    }

    #[test]
    fn event_writes_from_several_workers_add() {
        let first = merge_event_payload(
            None,
            r#"{"processed":4,"failed":1,"durations":{"count":4,"sum":20},"incoming":0}"#,
        )
        .unwrap();
        let second = merge_event_payload(
            Some(&first),
            r#"{"processed":3,"failed":0,"durations":{"count":3,"sum":9},"incoming":0}"#,
        )
        .unwrap();
        let bucket: Bucket = serde_json::from_str(&second).unwrap();
        assert_eq!(
            (bucket.processed, bucket.failed, bucket.durations.count),
            (7, 1, 7)
        );
    }

    #[test]
    fn sample_writes_keep_recorded_events() {
        let stored = merge_event_payload(
            Some("{}"),
            r#"{"processed":5,"failed":1,"durations":{"count":5,"sum":15},"incoming":0}"#,
        )
        .unwrap();
        let sampled = merge_sample_payload(
            Some(&stored),
            r#"{"processed":0,"failed":0,"durations":{"count":0,"sum":0},"incoming":8,"source":"estimated","backlog":2}"#,
        )
        .unwrap();
        let bucket: Bucket = serde_json::from_str(&sampled).unwrap();
        assert_eq!(
            (
                bucket.processed,
                bucket.failed,
                bucket.incoming,
                bucket.backlog
            ),
            (5, 1, 8, Some(2))
        );
        assert_eq!(bucket.source, Some(Source::Estimated));
    }

    #[test]
    fn confirmed_counter_reset_counts_the_new_total() {
        assert_eq!(confirmed_delta(Some(40), Some(10)), Some(30));
        assert_eq!(confirmed_delta(Some(10), Some(40)), Some(10));
        assert_eq!(confirmed_delta(Some(10), None), None);
    }

    #[test]
    fn unknown_source_does_not_hide_later_estimates() {
        let mut bucket = Bucket::default();
        bucket.combine_source(Source::Unknown);
        bucket.combine_source(Source::Estimated);
        assert_eq!(bucket.source, Some(Source::Estimated));
        bucket.combine_source(Source::Unknown);
        assert_eq!(bucket.source, Some(Source::Estimated));
    }
}
