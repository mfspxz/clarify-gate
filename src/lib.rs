//! clarify-gate: machine-checkable clarifying-question gate for lane briefs.
//!
//! WO-CLARIFY (Karpathy deep-research pattern, lensA §6): before a long
//! autonomous run, spend 30 seconds asking clarifying questions and save
//! hours of wrong-direction work. Rule: any lane brief declaring an estimate
//! >30 min must carry either a 3-question clarification round (Q/A recorded
//! pre-dispatch) or a declared no-questions waiver. Enforced at dispatch by
//! `~/workspace/full-send/brief-lint.sh`, which shells out to the
//! `clarify-gate` binary built from this crate.
//!
//! Zero dependencies: hand-rolled scanners, no regex crate.

/// Minutes above which a lane is "long" and the gate (or waiver) is required.
pub const LONG_LANE_MINUTES: f64 = 30.0;

/// Minimum complete Q/A pairs for a valid clarifying gate.
pub const REQUIRED_PAIRS: usize = 3;

/// One markdown section: normalized title + body lines (heading excluded).
#[derive(Debug, Clone)]
pub struct Section {
    pub title: String,
    pub body: Vec<String>,
}

/// A complete clarifying question + recorded answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GatePair {
    pub q: String,
    pub a: String,
}

/// A declared no-questions waiver.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Waiver {
    pub by: String,
    pub reason: String,
}

#[derive(Debug, Clone)]
pub enum PassKind {
    ShortLane { minutes: f64 },
    Gate { minutes: f64, pairs: usize },
    Waiver { minutes: f64, by: String },
}

#[derive(Debug, Clone)]
pub enum FailReason {
    NoEstimateSection,
    NoParsableDuration,
    LongLaneNoGate {
        minutes: f64,
        pairs_found: usize,
        waiver_section_present: bool,
    },
}

#[derive(Debug, Clone)]
pub enum Verdict {
    Pass(PassKind),
    Fail(FailReason),
}

/// Normalize a heading title: lowercase, hyphens/underscores -> spaces,
/// collapse whitespace, trim.
pub fn normalize_title(s: &str) -> String {
    s.replace(['-', '_'], " ")
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Split markdown text into sections. A section starts at a `#`-heading line
/// (1-6 hashes). Lines inside fenced code blocks are not headings.
pub fn split_sections(text: &str) -> Vec<Section> {
    let mut sections: Vec<Section> = Vec::new();
    let mut cur_title: Option<String> = None;
    let mut cur_body: Vec<String> = Vec::new();
    let mut in_fence = false;

    for line in text.lines() {
        let t = line.trim_start();
        if t.starts_with("```") {
            in_fence = !in_fence;
        }
        let heading = if in_fence {
            None
        } else {
            heading_title(line)
        };
        match heading {
            Some(title) => {
                if let Some(prev) = cur_title.take() {
                    sections.push(Section {
                        title: prev,
                        body: std::mem::take(&mut cur_body),
                    });
                }
                cur_title = Some(title);
            }
            None => {
                if cur_title.is_some() {
                    cur_body.push(line.to_string());
                }
            }
        }
    }
    if let Some(prev) = cur_title.take() {
        sections.push(Section {
            title: prev,
            body: cur_body,
        });
    }
    sections
}

/// Extract a normalized heading title from a line, or None.
fn heading_title(line: &str) -> Option<String> {
    let t = line.trim_start();
    let hashes = t.chars().take_while(|&c| c == '#').count();
    if hashes == 0 || hashes > 6 {
        return None;
    }
    let title = normalize_title(&t[hashes..]);
    if title.is_empty() {
        None
    } else {
        Some(title)
    }
}

/// Find a section by normalized key: exact title match first, then
/// first title containing the key.
pub fn find_section<'a>(sections: &'a [Section], key: &str) -> Option<&'a Section> {
    let key = normalize_title(key);
    sections
        .iter()
        .find(|s| s.title == key)
        .or_else(|| sections.iter().find(|s| s.title.contains(&key)))
}

/// Scan one line for `<number> <unit>` duration tokens; return the largest
/// value in minutes found on the line. Units: h/hr/hrs/hour(s),
/// m/min/mins/minute(s), case-insensitive. Single-letter h/m require a
/// non-alphabetic boundary so "10ms", "5M rows" (outside estimate sections
/// this is moot — parsing only runs inside ## Estimated duration) don't match.
pub fn max_minutes_in_line(line: &str) -> Option<f64> {
    let bytes = line.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    let mut best: Option<f64> = None;
    while i < len {
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < len && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
                i += 1;
            }
            let num: Option<f64> = line[start..i].parse().ok();
            let mut j = i;
            while j < len && (bytes[j] == b' ' || bytes[j] == b'\t') {
                j += 1;
            }
            let rest = line[j..].to_lowercase();
            let mut matched: Option<(usize, f64)> = None;
            for (u, mult) in [
                ("minutes", 1.0),
                ("minute", 1.0),
                ("mins", 1.0),
                ("min", 1.0),
                ("hours", 60.0),
                ("hour", 60.0),
                ("hrs", 60.0),
                ("hr", 60.0),
            ] {
                if rest.starts_with(u) {
                    matched = Some((u.len(), mult));
                    break;
                }
            }
            if matched.is_none() {
                // bare h / m with a word boundary (next char not a letter)
                if let Some(c) = rest.chars().next() {
                    let after = &rest[c.len_utf8()..];
                    let boundary = after
                        .chars()
                        .next()
                        .map(|n| !n.is_ascii_alphabetic())
                        .unwrap_or(true);
                    if boundary {
                        if c == 'h' {
                            matched = Some((1, 60.0));
                        } else if c == 'm' {
                            matched = Some((1, 1.0));
                        }
                    }
                }
            }
            if let (Some(n), Some((ulen, mult))) = (num, matched) {
                let mins = n * mult;
                best = Some(best.map_or(mins, |b: f64| b.max(mins)));
                i = j + ulen;
            }
            // else: number without a duration unit — keep scanning from i
        } else {
            i += 1;
        }
    }
    best
}

/// Largest duration in minutes declared across a section's lines.
pub fn max_minutes(lines: &[String]) -> Option<f64> {
    lines
        .iter()
        .filter_map(|l| max_minutes_in_line(l))
        .fold(None, |acc: Option<f64>, m| {
            Some(acc.map_or(m, |a: f64| a.max(m)))
        })
}

/// True when a value is an unfilled template placeholder: the entire value
/// is one `<...>` token (e.g. `<name>`, `<the answer>`). Placeholders never
/// count as questions, answers, or waiver fields — otherwise a dispatcher
/// could copy the template verbatim and sail through the gate with zero
/// clarification, which is exactly the failure class this gate exists to kill.
pub fn is_placeholder(v: &str) -> bool {
    let t = v.trim();
    t.len() >= 2
        && t.starts_with('<')
        && t.ends_with('>')
        && !t[1..t.len() - 1].contains(['<', '>'])
}

/// A value is usable as a question/answer/waiver field: non-empty and not
/// an unfilled placeholder.
pub fn usable(v: &str) -> bool {
    !v.trim().is_empty() && !is_placeholder(v)
}

/// Extract the text after a `Label:` / `LabelN:` prefix (case-insensitive).
/// Returns None when the label is absent; returns Some("") only when the
/// label is present but the value is empty (a defect, not a match).
fn labeled_value<'a>(line: &'a str, labels: &[&str]) -> Option<&'a str> {
    let t = line.trim();
    let low = t.to_lowercase();
    for k in labels {
        if low.starts_with(k) {
            // k is ASCII so byte indexing into t is safe.
            let after_k = t[k.len()..].trim_start();
            let digits = after_k
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .count();
            let after_d = after_k[digits..].trim_start();
            if let Some(val) = after_d.strip_prefix(':') {
                return Some(val.trim());
            }
        }
    }
    None
}

/// Split an inline `Q..: <q> — A..: <a>` (em dash, en dash, or spaced hyphen)
/// into (q, a). Returns None when the tail is not an A-label.
fn split_inline(q_and_a: &str) -> Option<(String, String)> {
    for sep in ["\u{2014}", "\u{2013}", " - "] {
        if let Some(pos) = q_and_a.find(sep) {
            let (q, tail) = q_and_a.split_at(pos);
            let tail = &tail[sep.len()..];
            if let Some(a) = labeled_value(tail, &["answer", "a"]) {
                if usable(q) && usable(a) {
                    return Some((q.trim().to_string(), a.to_string()));
                }
            }
        }
    }
    None
}

/// Parse complete Q/A pairs from a clarifying-gate section body.
/// Accepted forms:
///   Q1: <question>            (two-line; question and answer may each span
///   A1: <answer>               multiple lines — continuation lines append)
///   Q1: <question> — A: <answer>   (inline; em dash, en dash, or " - ")
/// A question with no following answer is dropped (dangling, not counted).
/// Lines starting with "Asked by:" / "Answered by:" are attribution metadata:
/// they close the in-progress pair and are otherwise ignored.
pub fn parse_gate_pairs(lines: &[String]) -> Vec<GatePair> {
    let mut pairs: Vec<GatePair> = Vec::new();
    // None = idle; Some((q, None)) = question awaiting answer;
    // Some((q, Some(a))) = pair being built (answer may still grow).
    let mut cur: Option<(String, Option<String>)> = None;

    let flush = |cur: &mut Option<(String, Option<String>)>,
                     pairs: &mut Vec<GatePair>| {
        if let Some((q, Some(a))) = cur.take() {
            if usable(&q) && usable(&a) {
                pairs.push(GatePair { q, a });
            }
        }
        // A question with no answer is dangling: dropped, not counted.
    };

    for line in lines {
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        let low = t.to_lowercase();
        // Attribution metadata closes the pair; it is not Q/A content.
        if low.starts_with("asked by") || low.starts_with("answered by") {
            flush(&mut cur, &mut pairs);
            continue;
        }
        if let Some(q) = labeled_value(t, &["question", "q"]) {
            flush(&mut cur, &mut pairs);
            if !usable(q) {
                continue;
            }
            if let Some((qq, aa)) = split_inline(q) {
                pairs.push(GatePair { q: qq, a: aa });
            } else {
                cur = Some((q.to_string(), None));
            }
            continue;
        }
        if let Some(a) = labeled_value(t, &["answer", "a"]) {
            match cur.take() {
                Some((q, None)) => {
                    cur = Some((q, Some(a.to_string())));
                }
                Some((q, Some(prev_a))) => {
                    // Previous pair is complete; this A-line is an orphan.
                    if usable(&q) && usable(&prev_a) {
                        pairs.push(GatePair { q, a: prev_a });
                    }
                }
                None => {
                    // Orphan answer with no question: ignored.
                }
            }
            continue;
        }
        // Continuation line: append to the in-progress question or answer.
        if let Some((q, a_opt)) = cur.take() {
            match a_opt {
                None => cur = Some((format!("{q} {t}"), None)),
                Some(a) => cur = Some((q, Some(format!("{a} {t}")))),
            }
        }
        // Otherwise: prose outside any Q/A — ignored.
    }
    flush(&mut cur, &mut pairs);
    pairs
}

/// Parse a no-questions waiver from its section body. Requires both
/// `Waived by: <name>` and `Reason: <text>` with non-empty values.
pub fn parse_waiver(lines: &[String]) -> Option<Waiver> {
    let mut by: Option<String> = None;
    let mut reason: Option<String> = None;
    for line in lines {
        let t = line.trim();
        let low = t.to_lowercase();
        if by.is_none() && low.starts_with("waived by") {
            // "waived by" is ASCII: byte indexing into t is safe.
            let v = t["waived by".len()..].trim_start();
            if let Some(v) = v.strip_prefix(':') {
                if usable(v) {
                    by = Some(v.trim().to_string());
                }
            }
        }
        if reason.is_none() && low.starts_with("reason") {
            let v = t["reason".len()..].trim_start();
            if let Some(v) = v.strip_prefix(':') {
                if usable(v) {
                    reason = Some(v.trim().to_string());
                }
            }
        }
    }
    match (by, reason) {
        (Some(by), Some(reason)) => Some(Waiver { by, reason }),
        _ => None,
    }
}

/// Evaluate a whole brief against the gate rule.
pub fn evaluate(text: &str) -> Verdict {
    let sections = split_sections(text);

    let est = match find_section(&sections, "estimated duration") {
        Some(s) => s,
        None => return Verdict::Fail(FailReason::NoEstimateSection),
    };
    let minutes = match max_minutes(&est.body) {
        Some(m) => m,
        None => return Verdict::Fail(FailReason::NoParsableDuration),
    };
    if minutes <= LONG_LANE_MINUTES {
        return Verdict::Pass(PassKind::ShortLane { minutes });
    }

    // Long lane: an explicit waiver wins over a gate section if both exist.
    let waiver_section = find_section(&sections, "no questions waiver");
    if let Some(wsec) = waiver_section {
        if let Some(w) = parse_waiver(&wsec.body) {
            return Verdict::Pass(PassKind::Waiver {
                minutes,
                by: w.by,
            });
        }
    }

    let gate_section = find_section(&sections, "clarifying gate");
    let pairs_found = gate_section
        .map(|g| parse_gate_pairs(&g.body).len())
        .unwrap_or(0);
    if pairs_found >= REQUIRED_PAIRS {
        return Verdict::Pass(PassKind::Gate {
            minutes,
            pairs: pairs_found,
        });
    }
    Verdict::Fail(FailReason::LongLaneNoGate {
        minutes,
        pairs_found,
        waiver_section_present: waiver_section.is_some(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn title_normalization() {
        assert_eq!(normalize_title("No-Questions Waiver"), "no questions waiver");
        assert_eq!(normalize_title("  Estimated   Duration "), "estimated duration");
        assert_eq!(normalize_title("CLARIFYING_GATE"), "clarifying gate");
    }

    #[test]
    fn sections_split_and_found() {
        let text = "# Brief\n\n## Estimated duration\n\n~45 min\n\n## Clarifying gate\n\nQ1: x\nA1: y\n";
        let secs = split_sections(text);
        assert!(find_section(&secs, "estimated duration").is_some());
        assert!(find_section(&secs, "clarifying gate").is_some());
        assert!(find_section(&secs, "missing").is_none());
        // partial title match
        assert!(find_section(&secs, "duration").is_some());
    }

    #[test]
    fn sections_ignore_fenced_code() {
        let text = "## Estimated duration\n\n```\n# not a heading\n```\n\n~45 min\n";
        let secs = split_sections(text);
        assert_eq!(secs.len(), 1);
        assert_eq!(secs[0].title, "estimated duration");
    }

    #[test]
    fn duration_tokens() {
        assert_eq!(max_minutes_in_line(">30 min"), Some(30.0));
        assert_eq!(max_minutes_in_line("about 45m"), Some(45.0));
        assert_eq!(max_minutes_in_line("~2 h"), Some(120.0));
        assert_eq!(max_minutes_in_line("1.5 hours"), Some(90.0));
        assert_eq!(max_minutes_in_line("30m"), Some(30.0));
        assert_eq!(max_minutes_in_line("wave-45 brief, 2026-10-10"), None);
        assert_eq!(max_minutes_in_line("no durations here"), None);
        assert_eq!(max_minutes_in_line("10ms latency budget"), None);
        // max wins
        assert_eq!(max_minutes(&lines(&["~30 min", ">2 h"])), Some(120.0));
    }

    #[test]
    fn gate_two_line_form() {
        let pairs = parse_gate_pairs(&lines(&[
            "Q1: what is the target?",
            "A1: the target is X",
            "Q2: which repo?",
            "A2: ~/workspace/x/",
            "Question 3: done-state?",
            "Answer 3: file exists",
        ]));
        assert_eq!(pairs.len(), 3);
        assert_eq!(pairs[0].q, "what is the target?");
        assert_eq!(pairs[2].a, "file exists");
    }

    #[test]
    fn gate_inline_form() {
        let pairs = parse_gate_pairs(&lines(&[
            "Q1: scope? \u{2014} A: repos only",
            "Q2: timebox? \u{2013} A1: 2h",
            "Q3: owner? - A: me",
        ]));
        assert_eq!(pairs.len(), 3);
    }

    #[test]
    fn gate_dangling_question_does_not_count() {
        let pairs = parse_gate_pairs(&lines(&[
            "Q1: answered?",
            "A1: yes",
            "Q2: dangling?",
            "Q3: also answered?",
            "A3: yes",
        ]));
        assert_eq!(pairs.len(), 2); // Q2 dropped
    }

    #[test]
    fn gate_multiline_question_and_answer() {
        let pairs = parse_gate_pairs(&lines(&[
            "Q1: what is the target,",
            "and what is the scope?",
            "A1: the target is X.",
            "It covers the repos only.",
            "Q2: when?",
            "A2: today",
            "Q3: who?",
            "A3: me",
            "Asked by: dispatcher | Answered by: op",
        ]));
        assert_eq!(pairs.len(), 3);
        assert!(pairs[0].q.contains("and what is the scope?"));
        assert!(pairs[0].a.contains("It covers the repos only."));
    }

    #[test]
    fn gate_empty_answer_does_not_count() {
        let pairs = parse_gate_pairs(&lines(&["Q1: q?", "A1:"]));
        assert_eq!(pairs.len(), 0);
    }

    #[test]
    fn waiver_parses() {
        let w = parse_waiver(&lines(&[
            "I have read the brief end-to-end.",
            "Waived by: dispatcher",
            "Reason: verbatim repeat of wave-43 pattern",
        ]));
        assert_eq!(
            w,
            Some(Waiver {
                by: "dispatcher".into(),
                reason: "verbatim repeat of wave-43 pattern".into()
            })
        );
    }

    #[test]
    fn waiver_needs_both_fields() {
        assert!(parse_waiver(&lines(&["Waived by: me"])).is_none());
        assert!(parse_waiver(&lines(&["Reason: obvious"])).is_none());
        assert!(parse_waiver(&lines(&["Waived by:", "Reason: x"])).is_none());
    }

    fn brief(est: &str, extra: &str) -> String {
        format!("# Brief\n\n## Estimated duration\n\n{est}\n\n{extra}")
    }

    #[test]
    fn evaluate_short_lane_passes_without_gate() {
        let v = evaluate(&brief("~20 min", ""));
        assert!(matches!(v, Verdict::Pass(PassKind::ShortLane { .. })));
        // exactly 30 min is short (rule is >30)
        let v = evaluate(&brief("30 min", ""));
        assert!(matches!(v, Verdict::Pass(PassKind::ShortLane { .. })));
    }

    #[test]
    fn evaluate_long_without_gate_fails() {
        let v = evaluate(&brief(">2 h", "## Mission\n\nDo things.\n"));
        assert!(matches!(
            v,
            Verdict::Fail(FailReason::LongLaneNoGate { .. })
        ));
    }

    #[test]
    fn evaluate_long_with_gate_passes() {
        let gate = "## Clarifying gate\n\nQ1: a?\nA1: b\nQ2: c?\nA2: d\nQ3: e?\nA3: f\n";
        let v = evaluate(&brief("~90 min", gate));
        assert!(matches!(v, Verdict::Pass(PassKind::Gate { pairs: 3, .. })));
    }

    #[test]
    fn evaluate_long_with_waiver_passes() {
        let w = "## No-questions waiver\n\nWaived by: op\nReason: repeat pattern\n";
        let v = evaluate(&brief("45 min", w));
        assert!(matches!(v, Verdict::Pass(PassKind::Waiver { .. })));
    }

    #[test]
    fn evaluate_missing_estimate_fails_closed() {
        let v = evaluate("# Brief\n\n## Mission\n\nDo things.\n");
        assert!(matches!(v, Verdict::Fail(FailReason::NoEstimateSection)));
    }

    #[test]
    fn evaluate_unparsable_estimate_fails() {
        let v = evaluate(&brief("a while", ""));
        assert!(matches!(v, Verdict::Fail(FailReason::NoParsableDuration)));
    }

    #[test]
    fn prose_starting_with_q_is_not_a_question() {
        // "Quick note: ..." must not parse as Q.
        let pairs = parse_gate_pairs(&lines(&["Quick note: this is prose", "Q1: real?", "A1: yes"]));
        assert_eq!(pairs.len(), 1);
    }

    #[test]
    fn placeholders_do_not_count() {
        assert!(is_placeholder("<name>"));
        assert!(is_placeholder("  <the answer> "));
        assert!(!is_placeholder("dispatcher"));
        assert!(!is_placeholder("<a> and more"));
        assert!(!is_placeholder(""));
        assert!(!is_placeholder("<unclosed"));
        // placeholder Q/A pairs are dropped
        let pairs = parse_gate_pairs(&lines(&[
            "Q1: <the question>",
            "A1: <the answer>",
            "Q2: real?",
            "A2: yes",
        ]));
        assert_eq!(pairs.len(), 1);
        // placeholder waiver is invalid
        assert!(parse_waiver(&lines(&["Waived by: <name>", "Reason: <reason>"])).is_none());
    }

    #[test]
    fn evaluate_template_placeholders_fail() {
        // A brief copied verbatim from the template (placeholders unfilled)
        // must NOT pass the gate.
        let gate = "## Clarifying gate\n\nQ1: <q>\nA1: <a>\nQ2: <q>\nA2: <a>\nQ3: <q>\nA3: <a>\n";
        let v = evaluate(&brief("~90 min", gate));
        assert!(matches!(
            v,
            Verdict::Fail(FailReason::LongLaneNoGate { pairs_found: 0, .. })
        ));
    }
}
