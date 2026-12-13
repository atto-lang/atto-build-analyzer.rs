mod input;
use std::{collections::BTreeMap, io, process::ExitCode};

#[derive(Debug, PartialEq, Eq)]
struct Timing {
    elapsed: u64,
    active: u64,
    stages: BTreeMap<String, u64>,
}

fn analyze(input: &str) -> Result<Timing, String> {
    let mut stages: BTreeMap<String, u64> = BTreeMap::new();
    let mut spans = Vec::new();
    for (line, record) in input.lines().enumerate() {
        let record = record.trim();
        if record.is_empty() || record.starts_with('#') {
            continue;
        }
        let fields: Vec<_> = record.split_ascii_whitespace().collect();
        let [stage, start, stop] = fields.as_slice() else {
            return Err(format!("line {}: expected STAGE START_MS END_MS", line + 1));
        };
        let number = |s: &str| {
            s.parse::<u64>()
                .map_err(|_| format!("line {}: invalid timestamp", line + 1))
        };
        let start = number(start)?;
        let stop = number(stop)?;
        let duration = stop
            .checked_sub(start)
            .ok_or_else(|| format!("line {}: reversed interval", line + 1))?;
        let accumulated = stages.entry((*stage).to_owned()).or_default();
        *accumulated = accumulated
            .checked_add(duration)
            .ok_or_else(|| format!("stage {stage} duration overflow"))?;
        spans.push((start, stop));
    }
    spans.sort_unstable();
    let Some(&(first, mut end)) = spans.first() else {
        return Err("no timing records".into());
    };
    let mut start = first;
    let mut active = 0;
    for &(next_start, next_end) in &spans[1..] {
        if next_start <= end {
            end = end.max(next_end);
        } else {
            active += end - start;
            start = next_start;
            end = next_end;
        }
    }
    active += end - start;
    Ok(Timing {
        elapsed: end - first,
        active,
        stages,
    })
}

fn run() -> Result<(), String> {
    if std::env::args_os().len() != 1 {
        return Err("unexpected arguments".into());
    }
    let input = input::text(io::stdin().lock(), 1024 * 1024).map_err(|e| e.to_string())?;
    let timing = analyze(&input)?;
    println!(
        "elapsed_ms={} active_ms={} idle_ms={}",
        timing.elapsed,
        timing.active,
        timing.elapsed - timing.active
    );
    for (stage, work) in timing.stages {
        println!("{stage}: work_ms={work}");
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unions_overlaps_and_reports_idle_gaps() {
        let result = analyze("parse 10 30\ncodegen 80 90\nparse 20 40").unwrap();
        assert_eq!(result.elapsed, 80);
        assert_eq!(result.active, 40);
        assert_eq!(result.stages["parse"], 40);
    }

    #[test]
    fn rejects_backwards_time() {
        assert!(analyze("parse 11 10").is_err());
    }
}
