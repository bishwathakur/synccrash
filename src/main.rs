use std::{process::ExitCode, time::Instant};
use synccrash::{Mode, Scenario, simulate_with_mode};

const HELP: &str = "SyncCrash: replay offline inventory sync failures\n\
Usage:\n  synccrash replay <seed> <scenario> [--buggy]\n  synccrash sweep <start-seed> <count> <scenario> [--buggy]\n\
Scenarios: clean, lost-ack, duplicate, delay, restart, mixed\n\
Exit codes: 0 passed, 1 invariant failed, 2 invalid input";

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    match run(&args) {
        Ok(passed) => ExitCode::from(u8::from(!passed)),
        Err(err) => {
            eprintln!("{err}\n\n{HELP}");
            ExitCode::from(2)
        }
    }
}

fn number(value: &str, field: &str) -> Result<u64, String> {
    value
        .parse()
        .map_err(|_| format!("{field} must be an unsigned 64-bit integer"))
}

fn run(args: &[&str]) -> Result<bool, String> {
    let (args, mode, suffix) = match args.strip_suffix(&["--buggy"]) {
        Some(rest @ ["replay" | "sweep", ..]) => (rest, Mode::Buggy, " --buggy"),
        _ => (args, Mode::Fixed, ""),
    };
    match *args {
        [] | ["-h"] | ["--help"] | ["help"] => {
            println!("{HELP}");
            Ok(true)
        }
        ["replay", seed, case] => {
            let report = simulate_with_mode(number(seed, "seed")?, case.parse()?, mode, true);
            print!("{report}");
            Ok(report.passed())
        }
        ["sweep", start, count, case] => {
            let start = number(start, "start-seed")?;
            let count = number(count, "count")?;
            let scenario: Scenario = case.parse()?;
            if !(1..=1_000_000).contains(&count) {
                return Err("count must be 1 to 1000000".into());
            }
            let last = start
                .checked_add(count - 1)
                .ok_or("seed range overflows u64")?;
            let timer = Instant::now();
            for seed in start..=last {
                if !simulate_with_mode(seed, scenario, mode, false).passed() {
                    print!("{}", simulate_with_mode(seed, scenario, mode, true));
                    println!("Reproduce: synccrash replay {seed} {case}{suffix}");
                    return Ok(false);
                }
            }
            println!(
                "PASS: {count} seeds ({start}..={last}), scenario={case}, wall_ms={}",
                timer.elapsed().as_millis()
            );
            Ok(true)
        }
        _ => Err("invalid arguments".into()),
    }
}
