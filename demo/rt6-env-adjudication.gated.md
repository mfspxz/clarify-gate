# LANE BRIEF: rt6-env-adjudication (wave-45)

## Mission

The wave-44 indy-143-tests-execution lane recorded a fresh, unadjudicated
finding: INDY-143-2026-10-09-RT6-ENV (rt6_gmail_intake live-gated tests
2 passed / 7 failed). Adjudicate it adjudication-first (DRIVER.md): determine
whether it is a genuine finding (CONFIRMED-OPEN), already fixed (FIXED-BY-EVIDENCE),
or a false positive / environmental flake (the lane attributed the failures to
the hatch_gws_cli privsep transport flake — verify this claim against actual
evidence: transport logs, test output, falsification seq 147). Record the
disposition as a falsification entry in ~/workspace/compute/falsification.jsonl
with measured command output. If genuinely open and fixable within the lane,
fix it and file a -FIX record. If it needs the transport (currently flaky) to
be healthy, state the retry condition precisely and hand it to the
indy-live-retest lane; do not burn cycles retrying a dead transport.

## Estimated duration

~90 min (adjudicate against evidence, verify the transport-flake attribution,
possibly fix, file falsification entry — a 1–2 h lane)

## Clarifying gate (WO-CLARIFY demo — 3-question round run against this brief)

Q1: The brief pins the finding to falsification seq 147 and demands one cheap
transport-health check first, but doesn't say what to do when the transport is
HEALTHY: adjudicate purely from recorded evidence, or re-run the
rt6_gmail_intake tests live?
A1: Adjudicate from recorded evidence only (seq 147 output + transport logs).
Live re-runs are out of scope — that is the indy-live-retest lane's job once
the retry condition fires. No re-run storm either way.

Q2: "Fix it if genuinely open and fixable within the lane" — what bounds
"fixable within the lane"? A test-expectation fix vs. a transport-layer repair
are very different commitments.
A2: Bounded to changes under ~/workspace/indy-reads/ (test expectations,
lane-local verification scripts). Anything inside the hatch_gws_cli transport
itself is out of scope — record CONFIRMED-OPEN with the retry condition and
hand to indy-live-retest.

Q3: The handoff to indy-live-retest requires a "precise retry condition" —
what fields must it carry so the retest lane can act without re-adjudicating?
A3: (a) the falsification seq of the adjudication verdict, (b) the exact
transport-health probe command + its current output, (c) the named observable
meaning "transport healthy — retest now" (probe exit 0 three times, 5 min
apart), (d) the test IDs to re-run.

Asked by: WO-CLARIFY demo | Answered by: dispatcher (resolved from brief text;
operator to confirm at real dispatch) | Date (UTC): 2026-10-11

## Repos / paths

~/workspace/indy-reads/ (read-only tests), ~/workspace/compute/ (falsification.jsonl append).

## Done-state (with evidence)

- Falsification entry with the adjudication verdict (CONFIRMED-OPEN /
  FIXED-BY-EVIDENCE / FALSE-POSITIVE) and measured command output quoted.
- If genuinely open: -FIX record filed, or a precise retry condition handed to indy-live-retest.
- No re-run storms against a dead transport (evidence of one cheap transport-health check first).

## Receipt convention

On completion the lane writes `~/workspace/full-send/waves/wave-45/rt6-env-adjudication.done.json`:
{lane, wave, status: done|failed|blocked, summary, evidence_paths[], gates_moved[], next_gaps[]}.
RECEIPTS MUST BE SIGNED (RT-SWEEP-2026-10-08-002). Sign with
`~/workspace/bin/sign-receipt.sh <payload.json> <lane> <wave> <out.done.json>`.
If the authority key is unavailable, signing fails — do NOT write an unsigned receipt and hope.

## Constraints

$0 only. No secret rotation (secret freeze stands). No external publishes,
no deploys, no destructive/irreversible external actions. No Cloudflare until
verified up — local-first. Privacy: nothing public.
Falsification.jsonl is append-only via `integrity.append_chained` — NEVER
read-modify-write (concurrent lanes append to it).

## FORBIDDEN GIT OPS (non-negotiable — survives any mission pressure)

- `git reset` (any mode, especially `--hard`) — NEVER: destroys uncommitted work across the whole tree.
- `git stash` (including `pop`/`drop`/`clear`) — NEVER: parks work where resets/concurrent lanes lose it.
- `git clean -f` / `-fd` — NEVER: deletes untracked fixtures/evidence.
- `git checkout --force` / `git switch --force` — NEVER: overwrites local modifications without asking.
- `git push --force` — NEVER: rewrites shared history.
- History rewriting — NEVER: `git rebase`, `git commit --amend`, `git filter-branch`, `git filter-repo`, BFG.
  Falsification and ledger history are append-only.

GM_PACK: off
<!-- justification: synthetic WO-CLARIFY demo/acceptance brief, not a real dispatch -->
