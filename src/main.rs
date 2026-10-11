//! clarify-gate CLI: validate a lane brief against the clarifying-question gate.
//!
//! Usage: clarify-gate <brief-file> [--json]
//! Exit 0: gate satisfied (or short lane). Exit 1: gate failed.
//! Exit 2: usage / file-read error.

use clarify_gate::{evaluate, FailReason, PassKind, Verdict, LONG_LANE_MINUTES, REQUIRED_PAIRS};

fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            _ => out.push(c),
        }
    }
    out
}

fn fmt_minutes(m: f64) -> String {
    if m.fract() == 0.0 {
        format!("{}", m as i64)
    } else {
        format!("{:.1}", m)
    }
}

fn print_help() {
    println!(
        "clarify-gate — clarifying-question gate for lane briefs (WO-CLARIFY)\n\
         \n\
         Usage: clarify-gate <brief-file> [--json]\n\
         \n\
         Rule: every brief must declare '## Estimated duration'. Lanes estimated\n\
         >{:.0} min must carry either '## Clarifying gate' ({} answered Q/A pairs,\n\
         recorded pre-dispatch) or '## No-questions waiver' (Waived by: + Reason:).\n\
         \n\
         Exit 0: pass. Exit 1: gate failed. Exit 2: usage/file error.",
        LONG_LANE_MINUTES, REQUIRED_PAIRS
    );
}

fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let mut as_json = false;
    let mut file: Option<&str> = None;
    for a in args.iter().skip(1) {
        match a.as_str() {
            "--json" => as_json = true,
            "-h" | "--help" => {
                print_help();
                return std::process::ExitCode::SUCCESS;
            }
            _ if file.is_none() => file = Some(a),
            _ => {}
        }
    }
    let path = match file {
        Some(p) => p,
        None => {
            eprintln!("usage: clarify-gate <brief-file> [--json]");
            return std::process::ExitCode::from(2);
        }
    };
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("clarify-gate: cannot read {path}: {e}");
            return std::process::ExitCode::from(2);
        }
    };

    let (verdict_str, mode, minutes, detail) = match evaluate(&text) {
        Verdict::Pass(PassKind::ShortLane { minutes }) => (
            "pass",
            "short",
            minutes,
            format!(
                "short lane (~{} min <= {:.0}): gate not required",
                fmt_minutes(minutes),
                LONG_LANE_MINUTES
            ),
        ),
        Verdict::Pass(PassKind::Gate { minutes, pairs }) => (
            "pass",
            "gate",
            minutes,
            format!(
                "clarifying gate satisfied: {} answered questions (~{} min lane)",
                pairs,
                fmt_minutes(minutes)
            ),
        ),
        Verdict::Pass(PassKind::Waiver { minutes, by }) => (
            "pass",
            "waiver",
            minutes,
            format!(
                "no-questions waiver by {} (~{} min lane)",
                by,
                fmt_minutes(minutes)
            ),
        ),
        Verdict::Fail(FailReason::NoEstimateSection) => (
            "fail",
            "none",
            0.0,
            "no '## Estimated duration' section — declare one (fail-closed); \
             lanes >30 min need a gate or waiver"
                .to_string(),
        ),
        Verdict::Fail(FailReason::NoParsableDuration) => (
            "fail",
            "none",
            0.0,
            "no parseable duration in '## Estimated duration' \
             (e.g. \"~45 min\", \">2 h\", \"30m\")"
                .to_string(),
        ),
        Verdict::Fail(FailReason::LongLaneNoGate {
            minutes,
            pairs_found,
            waiver_section_present,
        }) => (
            "fail",
            "none",
            minutes,
            format!(
                "~{} min lane needs '## Clarifying gate' ({} answered Qs) or \
                 '## No-questions waiver' (Waived by: + Reason:); found {} complete \
                 pairs, waiver section present: {}",
                fmt_minutes(minutes),
                REQUIRED_PAIRS,
                pairs_found,
                waiver_section_present
            ),
        ),
    };

    if as_json {
        println!(
            "{{\"brief\":\"{}\",\"verdict\":\"{}\",\"mode\":\"{}\",\"minutes\":{},\"detail\":\"{}\"}}",
            esc(path),
            verdict_str,
            mode,
            minutes,
            esc(&detail)
        );
    } else if verdict_str == "pass" {
        println!("PASS: {detail}");
    } else {
        eprintln!("FAIL: {detail}");
    }

    if verdict_str == "pass" {
        std::process::ExitCode::SUCCESS
    } else {
        std::process::ExitCode::from(1)
    }
}
