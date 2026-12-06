#![forbid(unsafe_code)]

use std::{cmp::Reverse, collections::BinaryHeap, fmt, str::FromStr};

const SCANNERS: usize = 2;
const RETRY: u64 = 10;
const MAX_ATTEMPTS: u8 = 5;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Scenario {
    Clean,
    LostAck,
    Duplicate,
    Delay,
    Restart,
    Mixed,
}

impl Scenario {
    pub const ALL: [Self; 6] = [
        Self::Clean,
        Self::LostAck,
        Self::Duplicate,
        Self::Delay,
        Self::Restart,
        Self::Mixed,
    ];
    pub const fn name(self) -> &'static str {
        match self {
            Self::Clean => "clean",
            Self::LostAck => "lost-ack",
            Self::Duplicate => "duplicate",
            Self::Delay => "delay",
            Self::Restart => "restart",
            Self::Mixed => "mixed",
        }
    }
}

impl FromStr for Scenario {
    type Err = String;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|case| case.name() == value)
            .ok_or_else(|| format!("unknown scenario: {value}"))
    }
}

#[derive(Clone, Copy)]
enum Fault {
    None,
    LostAck,
    Duplicate,
    Delay,
    Restart,
}

/// Local, specified PRNG: no wall clock or OS entropy enters a replay.
struct SplitMix64(u64);
impl SplitMix64 {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Event {
    Send {
        scanner: usize,
        attempt: u8,
    },
    Deliver {
        scanner: usize,
        attempt: u8,
        first_copy: bool,
    },
    Ack(usize),
    Reboot(u64),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mode {
    Fixed,
    Buggy,
}

impl Mode {
    const fn name(self) -> &'static str {
        match self {
            Self::Fixed => "fixed",
            Self::Buggy => "buggy",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Report {
    pub seed: u64,
    pub scenario: Scenario,
    pub mode: Mode,
    pub effects: [usize; SCANNERS],
    pub acknowledged: [bool; SCANNERS],
    pub trace: Vec<String>,
}

impl Report {
    pub fn passed(&self) -> bool {
        self.effects.iter().all(|&count| count == 1) && self.acknowledged.iter().all(|&ack| ack)
    }
}

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for line in &self.trace {
            writeln!(f, "{line}")?;
        }
        writeln!(
            f,
            "seed={} scenario={} mode={} {}",
            self.seed,
            self.scenario.name(),
            self.mode.name(),
            if self.passed() { "PASS" } else { "FAIL" }
        )?;
        writeln!(
            f,
            "expected=2 actual={} effects={:?} acknowledged={:?}",
            self.effects.iter().sum::<usize>(),
            self.effects,
            self.acknowledged
        )
    }
}

/// A journal entry is the inventory effect. The journal survives the modeled reboot.
struct Server {
    mode: Mode,
    journal: Vec<usize>,
    // One scan per scanner in v0.1. The scanner slot is the stable operation ID.
    seen: [bool; SCANNERS],
}
impl Server {
    fn apply(&mut self, scanner: usize) -> bool {
        if self.mode == Mode::Fixed && self.seen[scanner] {
            return false;
        }
        // One modeled atomic transition: the journal entry is the effect,
        // not a second write that could be lost between dedup and inventory.
        self.journal.push(scanner);
        self.seen[scanner] = true;
        true
    }

    fn reboot(&mut self) {
        self.seen = [false; SCANNERS];
        for &scanner in &self.journal {
            self.seen[scanner] = true;
        }
    }
}

pub fn simulate(seed: u64, scenario: Scenario, capture_trace: bool) -> Report {
    simulate_with_mode(seed, scenario, Mode::Fixed, capture_trace)
}

pub fn simulate_with_mode(
    seed: u64,
    scenario: Scenario,
    mode: Mode,
    capture_trace: bool,
) -> Report {
    let mut rng = SplitMix64(seed);
    let kinds = [
        Fault::None,
        Fault::LostAck,
        Fault::Duplicate,
        Fault::Delay,
        Fault::Restart,
    ];
    let faults = match scenario {
        Scenario::Clean => [Fault::None; SCANNERS],
        Scenario::Mixed => {
            std::array::from_fn(|_| kinds[(rng.next() % kinds.len() as u64) as usize])
        }
        Scenario::LostAck => [Fault::LostAck, Fault::None],
        Scenario::Duplicate => [Fault::Duplicate, Fault::None],
        Scenario::Delay => [Fault::Delay, Fault::None],
        Scenario::Restart => [Fault::Restart, Fault::None],
    };
    let mut sim = Simulation {
        rng,
        faults,
        queue: BinaryHeap::new(),
        seq: 0,
        down_until: None,
        server: Server {
            mode,
            journal: Vec::new(),
            seen: [false; SCANNERS],
        },
        acknowledged: [false; SCANNERS],
        trace: capture_trace.then(Vec::new),
    };
    for scanner in 0..SCANNERS {
        let time = sim.rng.next() % 4;
        sim.schedule(
            time,
            Event::Send {
                scanner,
                attempt: 1,
            },
        );
    }
    while let Some(Reverse((now, _, event))) = sim.queue.pop() {
        sim.step(now, event);
    }
    let mut effects = [0; SCANNERS];
    for &scanner in &sim.server.journal {
        effects[scanner] += 1;
    }
    Report {
        seed,
        scenario,
        mode,
        effects,
        acknowledged: sim.acknowledged,
        trace: sim.trace.unwrap_or_default(),
    }
}

struct Simulation {
    rng: SplitMix64,
    faults: [Fault; SCANNERS],
    queue: BinaryHeap<Reverse<(u64, u64, Event)>>,
    seq: u64,
    down_until: Option<u64>,
    server: Server,
    acknowledged: [bool; SCANNERS],
    trace: Option<Vec<String>>,
}

impl Simulation {
    fn schedule(&mut self, at: u64, event: Event) {
        self.queue.push(Reverse((at, self.seq, event)));
        self.seq += 1;
    }

    fn log(&mut self, now: u64, line: fmt::Arguments<'_>) {
        if let Some(trace) = &mut self.trace {
            trace.push(format!("t={now:03} {line}"));
        }
    }

    fn step(&mut self, now: u64, event: Event) {
        match event {
            Event::Send { scanner, attempt } => {
                if self.acknowledged[scanner] {
                    return;
                }
                self.log(
                    now,
                    format_args!("scanner {} sends attempt {attempt}", scanner + 1),
                );
                let base = 1 + self.rng.next() % 4;
                let initial = attempt == 1;
                let delay = if initial && matches!(self.faults[scanner], Fault::Delay) {
                    self.log(
                        now,
                        format_args!(
                            "network delays scanner {}'s first request past timeout",
                            scanner + 1
                        ),
                    );
                    base + RETRY + 5
                } else {
                    base
                };
                self.schedule(
                    now + delay,
                    Event::Deliver {
                        scanner,
                        attempt,
                        first_copy: true,
                    },
                );
                if initial && matches!(self.faults[scanner], Fault::Duplicate) {
                    self.log(
                        now,
                        format_args!("network duplicates scanner {}'s request", scanner + 1),
                    );
                    self.schedule(
                        now + delay + 1,
                        Event::Deliver {
                            scanner,
                            attempt,
                            first_copy: false,
                        },
                    );
                }
                if attempt < MAX_ATTEMPTS {
                    self.schedule(
                        now + RETRY,
                        Event::Send {
                            scanner,
                            attempt: attempt + 1,
                        },
                    );
                }
            }
            Event::Deliver {
                scanner,
                attempt,
                first_copy,
            } => {
                if self.down_until.is_some() {
                    self.log(
                        now,
                        format_args!("server offline; drops scanner {}'s request", scanner + 1),
                    );
                    return;
                }
                let applied = self.server.apply(scanner);
                self.log(
                    now,
                    format_args!(
                        "server {} scanner {} attempt {attempt}",
                        if applied { "applies" } else { "deduplicates" },
                        scanner + 1
                    ),
                );

                match (attempt, first_copy, self.faults[scanner]) {
                    (1, true, Fault::LostAck) => self.log(
                        now,
                        format_args!("network loses scanner {}'s acknowledgement", scanner + 1),
                    ),
                    (1, true, Fault::Restart) => {
                        self.log(
                            now,
                            format_args!("server crashes after commit, before acknowledgement"),
                        );
                        let until = now + 12;
                        self.down_until = Some(until);
                        self.schedule(until, Event::Reboot(until));
                    }
                    _ => {
                        let latency = 1 + self.rng.next() % 2;
                        self.schedule(now + latency, Event::Ack(scanner));
                    }
                }
            }
            Event::Ack(scanner) => {
                if !self.acknowledged[scanner] {
                    self.acknowledged[scanner] = true;
                    self.log(
                        now,
                        format_args!("scanner {} receives acknowledgement", scanner + 1),
                    );
                }
            }
            Event::Reboot(until) => {
                if self.down_until == Some(until) {
                    self.server.reboot();
                    self.down_until = None;
                    self.log(now, format_args!("server restarts with journal intact"));
                }
            }
        }
    }
}
