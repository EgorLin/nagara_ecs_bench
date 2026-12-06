//! Sample statistics, timed reports, and the 33-column benchmark CSV schema.

use std::path::Path;
use std::time::Instant;

use super::alloc::{alloc_snapshot, reset_peak};
use super::protocol::Config;

/// Summary statistics over per-op samples.
#[derive(Clone, Copy, Debug, Default)]
pub struct Stats {
    pub count: usize,
    pub min: f64,
    pub median: f64,
    pub mean: f64,
    pub p95: f64,
    pub p99: f64,
    pub max: f64,
    pub stddev: f64,
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let rank = (p * sorted.len() as f64).ceil() as usize;
    sorted[(rank.saturating_sub(1)).min(sorted.len() - 1)]
}

/// Summarizes samples; empty input yields all-zero [`Stats`].
pub fn summarize(samples: &[f64]) -> Stats {
    if samples.is_empty() {
        return Stats::default();
    }
    let mut sorted = samples.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

    let count = sorted.len();
    let mean = sorted.iter().sum::<f64>() / count as f64;
    let variance = sorted.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / count as f64;

    Stats {
        count,
        min: sorted[0],
        median: percentile(&sorted, 0.5),
        mean,
        p95: percentile(&sorted, 0.95),
        p99: percentile(&sorted, 0.99),
        max: sorted[count - 1],
        stddev: variance.sqrt(),
    }
}

/// Result of one measured cell (one arm, one sample protocol).
#[derive(Clone, Debug)]
pub struct Report {
    pub name: String,
    pub ns_per_op: Stats,
    pub samples_ns_per_op: Vec<f64>,
    pub warmup_samples: usize,
    pub allocs_per_op: f64,
    pub bytes_per_op: f64,
    pub setup_allocs: f64,
    pub setup_bytes: f64,
    pub live_bytes: f64,
    pub peak_bytes: f64,
    pub after_drop_bytes: f64,
}

impl Report {
    pub fn cv(&self) -> f64 {
        if self.ns_per_op.mean > 0.0 {
            self.ns_per_op.stddev / self.ns_per_op.mean
        } else {
            0.0
        }
    }

    pub fn is_noisy(&self) -> bool {
        self.cv() > 0.10
    }

    pub fn ns_per_entity(&self, entities: u64) -> f64 {
        if entities == 0 {
            0.0
        } else {
            self.ns_per_op.median / entities as f64
        }
    }

    pub fn live_bytes_entity(&self, entities: usize) -> f64 {
        if entities == 0 {
            0.0
        } else {
            self.live_bytes / entities as f64
        }
    }

    pub fn peak_bytes_entity(&self, entities: usize) -> f64 {
        if entities == 0 {
            0.0
        } else {
            self.peak_bytes / entities as f64
        }
    }

    pub fn after_drop_bytes_entity(&self, entities: usize) -> f64 {
        if entities == 0 {
            0.0
        } else {
            self.after_drop_bytes / entities as f64
        }
    }
}

/// Untimed observation of the data a timed arm produced or mutated.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Observation {
    pub count: u64,
    pub read_sum: Option<f64>,
    pub payload_digest: Option<u64>,
}

/// Combines independent round reports into one summary report (median of round medians).
pub fn combine_reports(reports: Vec<Report>) -> Report {
    if reports.len() == 1 {
        return reports.into_iter().next().expect("one report");
    }
    if reports.is_empty() {
        return Report {
            name: String::new(),
            ns_per_op: Stats::default(),
            samples_ns_per_op: Vec::new(),
            warmup_samples: 0,
            allocs_per_op: 0.0,
            bytes_per_op: 0.0,
            setup_allocs: 0.0,
            setup_bytes: 0.0,
            live_bytes: 0.0,
            peak_bytes: 0.0,
            after_drop_bytes: 0.0,
        };
    }
    let name = reports[0].name.clone();
    let ns: Vec<f64> = reports.iter().map(|r| r.ns_per_op.median).collect();
    let median = |values: Vec<f64>| summarize(&values).median;
    Report {
        name,
        ns_per_op: summarize(&ns),
        samples_ns_per_op: ns,
        warmup_samples: median(reports.iter().map(|r| r.warmup_samples as f64).collect()).round()
            as usize,
        allocs_per_op: median(reports.iter().map(|r| r.allocs_per_op).collect()),
        bytes_per_op: median(reports.iter().map(|r| r.bytes_per_op).collect()),
        setup_allocs: median(reports.iter().map(|r| r.setup_allocs).collect()),
        setup_bytes: median(reports.iter().map(|r| r.setup_bytes).collect()),
        live_bytes: median(reports.iter().map(|r| r.live_bytes).collect()),
        peak_bytes: median(reports.iter().map(|r| r.peak_bytes).collect()),
        after_drop_bytes: median(reports.iter().map(|r| r.after_drop_bytes).collect()),
    }
}

fn delta_u64(after: u64, before: u64) -> f64 {
    after.saturating_sub(before) as f64
}

fn delta_i128(after: u64, before: u64) -> f64 {
    after as i128 as f64 - before as i128 as f64
}

/// Runs `work(iterations)` repeatedly and summarizes per-op time.
pub fn run<F, R>(name: &str, config: &Config, mut work: F) -> Report
where
    F: FnMut(u64) -> R,
{
    let mut warmup_used = 0usize;
    for _ in 0..config.warmup_samples {
        let iter_start = Instant::now();
        std::hint::black_box(work(config.iterations_per_sample));
        warmup_used += 1;
        if let Some(slow_ms) = config.slow_warmup_ms
            && iter_start.elapsed().as_millis() >= u128::from(slow_ms)
        {
            break;
        }
    }

    let mut samples = Vec::with_capacity(config.samples);
    let mut allocs = Vec::with_capacity(config.samples);
    let mut bytes = Vec::with_capacity(config.samples);
    let mut peaks = Vec::with_capacity(config.samples);
    let round_start = Instant::now();
    let min_samples = config.min_samples.min(config.samples).max(1);
    for _ in 0..config.samples {
        let before = alloc_snapshot();
        reset_peak();
        let start = Instant::now();
        let result = work(config.iterations_per_sample);
        let elapsed = start.elapsed();
        let after = alloc_snapshot();
        std::hint::black_box(result);
        samples.push(elapsed.as_nanos() as f64 / config.iterations_per_sample as f64);
        allocs.push(delta_u64(after.allocs, before.allocs));
        bytes.push(delta_u64(after.bytes, before.bytes));
        peaks.push(delta_u64(after.peak, before.live));
        if let Some(max_ms) = config.max_round_ms
            && samples.len() >= min_samples
            && round_start.elapsed().as_millis() >= u128::from(max_ms)
        {
            break;
        }
    }

    Report {
        name: name.to_string(),
        ns_per_op: summarize(&samples),
        samples_ns_per_op: samples,
        warmup_samples: warmup_used,
        allocs_per_op: summarize(&allocs).median,
        bytes_per_op: summarize(&bytes).median,
        setup_allocs: 0.0,
        setup_bytes: 0.0,
        live_bytes: 0.0,
        peak_bytes: summarize(&peaks).median,
        after_drop_bytes: 0.0,
    }
}

/// Runs a workload with untimed setup and cleanup per sample.
pub fn run_batched<S, F, W, R>(name: &str, config: &Config, setup: F, work: W) -> Report
where
    F: FnMut() -> S,
    W: FnMut(&mut S) -> R,
{
    run_batched_inner(name, config, setup, work, NoObserver)
}

trait SampleObserver<S> {
    fn observe(&mut self, state: &mut S);
}

struct NoObserver;

impl<S> SampleObserver<S> for NoObserver {
    #[inline(always)]
    fn observe(&mut self, _state: &mut S) {}
}

impl<S, O> SampleObserver<S> for O
where
    O: FnMut(&mut S) -> Observation,
{
    #[inline(always)]
    fn observe(&mut self, state: &mut S) {
        std::hint::black_box(self(state));
    }
}

/// [`run_batched`] with an untimed post-work observation hook.
pub fn run_batched_observed<S, F, W, R, O>(
    name: &str,
    config: &Config,
    setup: F,
    work: W,
    observe: O,
) -> Report
where
    F: FnMut() -> S,
    W: FnMut(&mut S) -> R,
    O: FnMut(&mut S) -> Observation,
{
    run_batched_inner(name, config, setup, work, observe)
}

fn run_batched_inner<S, F, W, R, O>(
    name: &str,
    config: &Config,
    mut setup: F,
    mut work: W,
    mut observe: O,
) -> Report
where
    F: FnMut() -> S,
    W: FnMut(&mut S) -> R,
    O: SampleObserver<S>,
{
    let mut warmup_used = 0usize;
    for _ in 0..config.warmup_samples {
        let iter_start = Instant::now();
        let mut state = setup();
        std::hint::black_box(work(&mut state));
        observe.observe(&mut state);
        drop(state);
        warmup_used += 1;
        if let Some(slow_ms) = config.slow_warmup_ms
            && iter_start.elapsed().as_millis() >= u128::from(slow_ms)
        {
            break;
        }
    }

    let mut samples = Vec::with_capacity(config.samples);
    let mut allocs = Vec::with_capacity(config.samples);
    let mut bytes = Vec::with_capacity(config.samples);
    let mut setup_allocs = Vec::with_capacity(config.samples);
    let mut setup_bytes = Vec::with_capacity(config.samples);
    let mut live = Vec::with_capacity(config.samples);
    let mut peaks = Vec::with_capacity(config.samples);
    let mut after_drop = Vec::with_capacity(config.samples);

    let round_start = Instant::now();
    let min_samples = config.min_samples.min(config.samples).max(1);
    for _ in 0..config.samples {
        let base = alloc_snapshot();
        reset_peak();
        let mut state = setup();
        let after_setup = alloc_snapshot();
        let start = Instant::now();
        let result = work(&mut state);
        let elapsed = start.elapsed();
        let after_work = alloc_snapshot();
        std::hint::black_box(result);
        observe.observe(&mut state);
        drop(state);
        let after_drop_snapshot = alloc_snapshot();

        samples.push(elapsed.as_nanos() as f64 / config.iterations_per_sample as f64);
        allocs.push(delta_u64(after_work.allocs, after_setup.allocs));
        bytes.push(delta_u64(after_work.bytes, after_setup.bytes));
        setup_allocs.push(delta_u64(after_setup.allocs, base.allocs));
        setup_bytes.push(delta_u64(after_setup.bytes, base.bytes));
        live.push(delta_u64(after_work.live, base.live));
        peaks.push(delta_u64(after_work.peak, base.live));
        after_drop.push(delta_i128(after_drop_snapshot.live, base.live));

        if let Some(max_ms) = config.max_round_ms
            && samples.len() >= min_samples
            && round_start.elapsed().as_millis() >= u128::from(max_ms)
        {
            break;
        }
    }

    Report {
        name: name.to_string(),
        ns_per_op: summarize(&samples),
        samples_ns_per_op: samples,
        warmup_samples: warmup_used,
        allocs_per_op: summarize(&allocs).median,
        bytes_per_op: summarize(&bytes).median,
        setup_allocs: summarize(&setup_allocs).median,
        setup_bytes: summarize(&setup_bytes).median,
        live_bytes: summarize(&live).median,
        peak_bytes: summarize(&peaks).median,
        after_drop_bytes: summarize(&after_drop).median,
    }
}

/// Opaque to the optimizer.
#[inline(always)]
pub fn black_box<T>(x: T) -> T {
    std::hint::black_box(x)
}

// --------------------------------------------------------------------- CSV

/// One row of the 33-column benchmark CSV schema.
#[derive(Clone, Debug, Default)]
pub struct Row {
    pub checklist_revision: String,
    pub family: String,
    pub workload: String,
    pub entities: usize,
    pub components: usize,
    pub types: usize,
    pub layout: String,
    pub arm: String,
    pub arm_version: String,
    pub role: String,
    pub round: Option<usize>,
    pub samples: usize,
    pub warmup: usize,
    pub ns_op: Option<f64>,
    pub ns_entity: Option<f64>,
    pub cv: Option<f64>,
    pub ratio: Option<f64>,
    pub allocs_op: Option<f64>,
    pub bytes_op: Option<f64>,
    pub setup_allocs: Option<f64>,
    pub setup_bytes: Option<f64>,
    pub live_bytes_entity: Option<f64>,
    pub peak_bytes_entity: Option<f64>,
    pub after_drop_bytes: Option<f64>,
    pub allocs_observable: bool,
    pub load: Option<f64>,
    pub host: String,
    pub rustc: String,
    pub commit: String,
    pub allocator: String,
    pub protocol: String,
    pub validity: String,
    pub note: String,
}

pub const CSV_HEADER: &str = "checklist_revision,family,workload,entities,components,types,layout,arm,arm_version,role,round,samples,warmup,ns_op,ns_entity,cv,ratio,allocs_op,bytes_op,setup_allocs,setup_bytes,live_bytes_entity,peak_bytes_entity,after_drop_bytes,allocs_observable,load,host,rustc,commit,allocator,protocol,validity,note";

pub fn csv_field(value: &str) -> String {
    if value.contains(',')
        || value.contains('"')
        || value.contains('\n')
        || value.contains('\r')
    {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

fn number(value: Option<f64>, precision: usize) -> String {
    value
        .map(|value| format!("{value:.precision$}"))
        .unwrap_or_default()
}

fn alloc_number(value: Option<f64>, observable: bool, precision: usize) -> String {
    if observable {
        number(value, precision)
    } else {
        "n/a".to_string()
    }
}

impl Row {
    pub fn csv_line(&self) -> String {
        let fields = [
            self.checklist_revision.clone(),
            self.family.clone(),
            self.workload.clone(),
            self.entities.to_string(),
            self.components.to_string(),
            self.types.to_string(),
            self.layout.clone(),
            self.arm.clone(),
            self.arm_version.clone(),
            self.role.clone(),
            self.round.map(|r| r.to_string()).unwrap_or_default(),
            self.samples.to_string(),
            self.warmup.to_string(),
            number(self.ns_op, 3),
            number(self.ns_entity, 6),
            number(self.cv, 2),
            number(self.ratio, 4),
            alloc_number(self.allocs_op, self.allocs_observable, 1),
            alloc_number(self.bytes_op, self.allocs_observable, 0),
            alloc_number(self.setup_allocs, self.allocs_observable, 1),
            alloc_number(self.setup_bytes, self.allocs_observable, 0),
            alloc_number(self.live_bytes_entity, self.allocs_observable, 2),
            alloc_number(self.peak_bytes_entity, self.allocs_observable, 2),
            alloc_number(self.after_drop_bytes, self.allocs_observable, 2),
            self.allocs_observable.to_string(),
            number(self.load, 2),
            self.host.clone(),
            self.rustc.clone(),
            self.commit.clone(),
            self.allocator.clone(),
            self.protocol.clone(),
            self.validity.clone(),
            self.note.clone(),
        ];
        fields
            .iter()
            .map(|field| csv_field(field))
            .collect::<Vec<_>>()
            .join(",")
    }
}

/// Serializes rows with [`CSV_HEADER`].
pub fn csv_text(rows: &[Row]) -> String {
    let mut out = String::new();
    out.push_str(CSV_HEADER);
    out.push('\n');
    for row in rows {
        out.push_str(&row.csv_line());
        out.push('\n');
    }
    out
}

/// Writes rows to `path`, creating parent directories when needed.
pub fn write_csv(rows: &[Row], path: &str) -> Result<(), String> {
    if let Some(parent) = Path::new(path).parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("create directory for {path}: {e}"))?;
    }
    std::fs::write(path, csv_text(rows)).map_err(|e| format!("write csv {path}: {e}"))
}

/// Prints a compact summary table for terminal runs.
pub fn print_table(rows: &[Row]) {
    println!(
        "{:<16} {:<26} {:>9} {:>5} {:>11} {:>7} {:>8} {:>8} {:>9}",
        "arm", "workload", "entities", "round", "ns/entity", "cv%", "ratio", "allocs", "validity"
    );
    for row in rows {
        let allocs = if !row.allocs_observable {
            "n/a".into()
        } else {
            row.allocs_op
                .map(|v| format!("{v:.1}"))
                .unwrap_or_else(|| "-".into())
        };
        println!(
            "{:<16} {:<26} {:>9} {:>5} {:>11} {:>7} {:>8} {:>8} {:>9}",
            row.arm,
            row.workload,
            row.entities,
            row.round.map(|r| r.to_string()).unwrap_or_else(|| "-".into()),
            row.ns_entity
                .map(|v| format!("{v:.4}"))
                .unwrap_or_else(|| "-".into()),
            row.cv
                .map(|v| format!("{v:.1}"))
                .unwrap_or_else(|| "-".into()),
            row.ratio
                .map(|v| format!("{v:.4}"))
                .unwrap_or_else(|| "-".into()),
            allocs,
            row.validity,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stats_of_known_values() {
        let s = summarize(&[1.0, 2.0, 3.0, 4.0, 5.0]);
        assert_eq!(s.count, 5);
        assert_eq!(s.min, 1.0);
        assert_eq!(s.max, 5.0);
        assert_eq!(s.median, 3.0);
        assert_eq!(s.mean, 3.0);
    }

    #[test]
    fn cv_is_zero_for_identical_samples() {
        let r = Report {
            name: "x".into(),
            ns_per_op: summarize(&[2.0, 2.0, 2.0]),
            samples_ns_per_op: vec![2.0, 2.0, 2.0],
            warmup_samples: 0,
            allocs_per_op: 0.0,
            bytes_per_op: 0.0,
            setup_allocs: 0.0,
            setup_bytes: 0.0,
            live_bytes: 0.0,
            peak_bytes: 0.0,
            after_drop_bytes: 0.0,
        };
        assert_eq!(r.cv(), 0.0);
        assert!(!r.is_noisy());
    }

    #[test]
    fn csv_header_has_33_columns() {
        assert_eq!(CSV_HEADER.split(',').count(), 33);
        assert_eq!(Row::default().csv_line().split(',').count(), 33);
    }

    #[test]
    fn unobservable_allocation_fields_are_n_a() {
        let row = Row {
            family: "creation".into(),
            workload: "spawn_bundle".into(),
            arm: "flecs".into(),
            allocs_observable: false,
            ..Row::default()
        };
        let line = row.csv_line();
        let fields: Vec<&str> = line.split(',').collect();
        let header: Vec<&str> = CSV_HEADER.split(',').collect();
        let index = |name: &str| header.iter().position(|column| *column == name).unwrap();
        assert_eq!(fields[index("allocs_op")], "n/a");
        assert_eq!(fields[index("bytes_op")], "n/a");
        assert_eq!(fields[index("setup_allocs")], "n/a");
        assert_eq!(fields[index("live_bytes_entity")], "n/a");
        assert_eq!(fields[index("peak_bytes_entity")], "n/a");
        assert_eq!(fields[index("after_drop_bytes")], "n/a");
    }

    #[test]
    fn observable_allocation_fields_are_numbers() {
        let row = Row {
            family: "creation".into(),
            workload: "spawn_bundle".into(),
            arm: "nagara_ecs".into(),
            allocs_observable: true,
            allocs_op: Some(1.0),
            bytes_op: Some(8.0),
            setup_allocs: Some(2.0),
            setup_bytes: Some(16.0),
            live_bytes_entity: Some(4.0),
            peak_bytes_entity: Some(8.0),
            after_drop_bytes: Some(0.0),
            ..Row::default()
        };
        let line = row.csv_line();
        let fields: Vec<&str> = line.split(',').collect();
        let header: Vec<&str> = CSV_HEADER.split(',').collect();
        let index = |name: &str| header.iter().position(|column| *column == name).unwrap();
        assert_eq!(fields[index("allocs_op")], "1.0");
        assert_eq!(fields[index("bytes_op")], "8");
        assert_eq!(fields[index("setup_allocs")], "2.0");
        assert_eq!(fields[index("live_bytes_entity")], "4.00");
        assert_eq!(fields[index("peak_bytes_entity")], "8.00");
    }

    #[test]
    fn csv_escapes_notes() {
        let row = Row {
            note: "a,b\"c".into(),
            ..Row::default()
        };
        assert!(row.csv_line().ends_with("\"a,b\"\"c\""));
    }

    #[test]
    fn combined_report_is_median_of_rounds() {
        let report = |ns: f64| Report {
            name: "x".into(),
            ns_per_op: summarize(&[ns]),
            samples_ns_per_op: vec![ns],
            warmup_samples: 0,
            allocs_per_op: ns,
            bytes_per_op: ns,
            setup_allocs: 0.0,
            setup_bytes: 0.0,
            live_bytes: 0.0,
            peak_bytes: 0.0,
            after_drop_bytes: 0.0,
        };
        let combined = combine_reports(vec![report(1.0), report(3.0), report(2.0)]);
        assert_eq!(combined.ns_per_op.median, 2.0);
        assert_eq!(combined.allocs_per_op, 2.0);
    }

    #[test]
    fn observer_runs_after_work_before_drop() {
        use std::cell::RefCell;
        use std::rc::Rc;

        let log = Rc::new(RefCell::new(Vec::<&'static str>::new()));
        struct State(Rc<RefCell<Vec<&'static str>>>);
        impl Drop for State {
            fn drop(&mut self) {
                self.0.borrow_mut().push("drop");
            }
        }
        let cfg = Config {
            samples: 1,
            min_samples: 1,
            warmup_samples: 1,
            iterations_per_sample: 1,
            max_round_ms: None,
            slow_warmup_ms: None,
        };
        run_batched_observed(
            "observed",
            &cfg,
            || {
                log.borrow_mut().push("setup");
                State(Rc::clone(&log))
            },
            |_| log.borrow_mut().push("work"),
            |_| {
                log.borrow_mut().push("observe");
                Observation::default()
            },
        );
        assert_eq!(
            *log.borrow(),
            vec!["setup", "work", "observe", "drop", "setup", "work", "observe", "drop"]
        );
    }

    #[test]
    fn adaptive_budget_caps_slow_samples_and_warmup() {
        let cfg = Config {
            samples: 30,
            min_samples: 5,
            warmup_samples: 5,
            iterations_per_sample: 1,
            max_round_ms: Some(120),
            slow_warmup_ms: Some(10),
        };
        let report = run("slow", &cfg, |_| {
            std::thread::sleep(std::time::Duration::from_millis(20));
        });
        assert_eq!(report.warmup_samples, 1);
        assert!(
            (5..30).contains(&report.ns_per_op.count),
            "expected 5..30 samples, got {}",
            report.ns_per_op.count
        );
    }

    #[test]
    fn adaptive_budget_keeps_full_samples_for_fast_work() {
        let cfg = Config {
            samples: 10,
            min_samples: 5,
            warmup_samples: 3,
            iterations_per_sample: 1,
            max_round_ms: Some(2000),
            slow_warmup_ms: Some(100),
        };
        let report = run("fast", &cfg, |iters| iters);
        assert_eq!(report.warmup_samples, 3);
        assert_eq!(report.ns_per_op.count, 10);
    }
}
