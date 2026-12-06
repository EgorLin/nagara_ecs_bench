//! Measurement protocol, round selection, stability, and validity labels.

/// Sampling profiles. `Gate` runs one discarded warmup round plus three
/// measured rounds; `Probe` runs a single light round.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProtocolKind {
    Gate,
    Probe,
}

impl ProtocolKind {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "gate" | "standard" | "full" => Some(Self::Gate),
            "probe" | "light" | "smoke" => Some(Self::Probe),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Gate => "gate",
            Self::Probe => "probe",
        }
    }
}

/// Sampling parameters for a benchmark run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Protocol {
    pub kind: ProtocolKind,
    /// Timed samples per round.
    pub samples: usize,
    /// Minimum timed samples per round before a round time cap may stop early.
    pub min_samples: usize,
    /// Discarded warmup samples inside each round.
    pub warmup: usize,
    /// Leading rounds run as warmup and omitted from output.
    pub discard_rounds: usize,
    /// Rounds included in CSV output and summaries.
    pub measured_rounds: usize,
    /// Optional per-round wall-clock budget (ms) once `min_samples` are collected.
    pub max_round_ms: Option<u64>,
    /// Optional single-warmup threshold (ms) above which warmup stops after 1 pass.
    pub slow_warmup_ms: Option<u64>,
}

impl Protocol {
    pub const fn gate() -> Self {
        Self {
            kind: ProtocolKind::Gate,
            samples: 30,
            min_samples: 5,
            warmup: 5,
            discard_rounds: 1,
            measured_rounds: 3,
            max_round_ms: Some(1500),
            slow_warmup_ms: Some(100),
        }
    }

    pub const fn probe() -> Self {
        Self {
            kind: ProtocolKind::Probe,
            samples: 3,
            min_samples: 3,
            warmup: 1,
            discard_rounds: 0,
            measured_rounds: 1,
            max_round_ms: None,
            slow_warmup_ms: None,
        }
    }

    pub fn from_kind(kind: ProtocolKind) -> Self {
        match kind {
            ProtocolKind::Gate => Self::gate(),
            ProtocolKind::Probe => Self::probe(),
        }
    }

    pub fn total_rounds(self) -> usize {
        self.discard_rounds + self.measured_rounds
    }

    /// Returns true if `round` is a measured round.
    pub fn is_measured(self, round: usize) -> bool {
        round >= self.discard_rounds && round < self.total_rounds()
    }

    pub fn config(self) -> Config {
        Config {
            samples: self.samples,
            min_samples: self.min_samples,
            warmup_samples: self.warmup,
            iterations_per_sample: 1,
            max_round_ms: self.max_round_ms,
            slow_warmup_ms: self.slow_warmup_ms,
        }
    }
}

/// Sampling configuration passed to the measurement runners.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    pub samples: usize,
    pub min_samples: usize,
    pub warmup_samples: usize,
    pub iterations_per_sample: u64,
    pub max_round_ms: Option<u64>,
    pub slow_warmup_ms: Option<u64>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            samples: 30,
            min_samples: 30,
            warmup_samples: 5,
            iterations_per_sample: 1,
            max_round_ms: None,
            slow_warmup_ms: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Validity {
    Gate,
    Probe,
    Invalid,
}

impl Validity {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Gate => "gate",
            Self::Probe => "probe",
            Self::Invalid => "invalid",
        }
    }
}

/// Max/min spread. Empty and single-value sets have spread 1.0.
pub fn spread(values: &[f64]) -> f64 {
    if values.len() <= 1 {
        return 1.0;
    }
    let min = values.iter().copied().fold(f64::INFINITY, f64::min);
    let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if min <= 0.0 {
        f64::INFINITY
    } else {
        max / min
    }
}

pub const SUBJECT_SPREAD_LIMIT: f64 = 1.15;
pub const RATIO_SPREAD_LIMIT: f64 = 1.25;

/// Computes cell validity from stability spreads and protocol kind.
pub fn validity(protocol: Protocol, subject_spread: f64, ratio_spread: f64) -> Validity {
    if !subject_spread.is_finite()
        || !ratio_spread.is_finite()
        || subject_spread > SUBJECT_SPREAD_LIMIT
        || ratio_spread > RATIO_SPREAD_LIMIT
    {
        return Validity::Invalid;
    }
    match protocol.kind {
        ProtocolKind::Gate if protocol.measured_rounds < 3 => Validity::Invalid,
        ProtocolKind::Gate => Validity::Gate,
        ProtocolKind::Probe => Validity::Probe,
    }
}

/// Round-major arm order: round `r` starts at arm `r % n` and visits each arm once.
pub fn rotated_arm_order(round: usize, n: usize) -> Vec<usize> {
    if n == 0 {
        return Vec::new();
    }
    (0..n).map(|i| (round + i) % n).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gate_has_one_discarded_round_and_three_measured() {
        let protocol = Protocol::gate();
        assert_eq!(protocol.total_rounds(), 4);
        assert!(!protocol.is_measured(0));
        assert_eq!(
            (1..4).filter(|round| protocol.is_measured(*round)).collect::<Vec<_>>(),
            vec![1, 2, 3]
        );
    }

    #[test]
    fn probe_is_three_samples_one_warmup_one_round() {
        let protocol = Protocol::probe();
        assert_eq!(protocol.samples, 3);
        assert_eq!(protocol.warmup, 1);
        assert_eq!(protocol.total_rounds(), 1);
        assert!(protocol.is_measured(0));
    }

    #[test]
    fn probe_is_never_gate() {
        assert_eq!(validity(Protocol::probe(), 1.0, 1.0), Validity::Probe);
        assert_eq!(validity(Protocol::gate(), 1.0, 1.0), Validity::Gate);
    }

    #[test]
    fn gate_requires_three_measured_rounds() {
        let mut protocol = Protocol::gate();
        protocol.measured_rounds = 2;
        assert_eq!(validity(protocol, 1.0, 1.0), Validity::Invalid);
        protocol.measured_rounds = 3;
        assert_eq!(validity(protocol, 1.0, 1.0), Validity::Gate);
    }

    #[test]
    fn stability_limits_mark_invalid() {
        assert_eq!(validity(Protocol::gate(), 1.1501, 1.0), Validity::Invalid);
        assert_eq!(validity(Protocol::gate(), 1.0, 1.2501), Validity::Invalid);
        assert_eq!(validity(Protocol::gate(), 1.15, 1.25), Validity::Gate);
    }

    #[test]
    fn spread_of_values() {
        assert_eq!(spread(&[]), 1.0);
        assert_eq!(spread(&[2.0]), 1.0);
        assert_eq!(spread(&[1.0, 1.5, 2.0]), 2.0);
        assert!(spread(&[0.0, 1.0]).is_infinite());
    }

    #[test]
    fn rotation_is_round_major() {
        assert_eq!(rotated_arm_order(0, 4), vec![0, 1, 2, 3]);
        assert_eq!(rotated_arm_order(1, 4), vec![1, 2, 3, 0]);
        assert_eq!(rotated_arm_order(2, 4), vec![2, 3, 0, 1]);
        assert_eq!(rotated_arm_order(5, 4), vec![1, 2, 3, 0]);
        assert_eq!(rotated_arm_order(2, 3), vec![2, 0, 1]);
        assert!(rotated_arm_order(0, 0).is_empty());
    }

    #[test]
    fn every_round_visits_each_arm_once() {
        for round in 0..7 {
            for n in 1..=6 {
                let mut order = rotated_arm_order(round, n);
                order.sort_unstable();
                assert_eq!(order, (0..n).collect::<Vec<_>>());
            }
        }
    }
}
