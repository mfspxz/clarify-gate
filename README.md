# clarify-gate

Machine-checkable clarifying-question gate for lane briefs. Rust, zero
dependencies.

**Source:** WO-CLARIFY, Karpathy lensA §6 (deep-research pattern):
before a tens-of-minutes run, the model asks clarifying questions — 30
seconds of asking saves 10 minutes of wrong-direction research. Full-send
lanes launch multi-hour runs off one-line briefs with no clarifying gate;
the first ambiguity compounds for hours. This is the gate.

## Rule

Every lane brief must declare `## Estimated duration`. Lanes estimated
**>30 min** must carry **either**:

- `## Clarifying gate` — a 3-question clarification round, Q/A recorded
  pre-dispatch, or
- `## No-questions waiver` — a declared waiver (`Waived by:` + `Reason:`),
  recorded in the lane's `.done.json` receipt as
  `"clarify_gate": "waiver:<who>"`.

No estimate = no dispatch (fail-closed). Unfilled `<...>` placeholders do
not count as questions, answers, or waiver fields — a brief copied verbatim
from the template fails the gate.

## Brief format (what the parser accepts)

```markdown
## Estimated duration

~90 min            # any of: 45m, 30 min, >2 h, 1.5 hours — max wins

## Clarifying gate

Q1: <highest-risk ambiguity>
A1: <answer resolved before dispatch>     # may span multiple lines
Q2: <second>
A2: <answer>
Q3: <third>
A3: <answer>
Asked by: <dispatcher> | Answered by: <authority> | Date (UTC): ...

## No-questions waiver        # ALTERNATIVE to the gate, not both

Waived by: <name>
Reason: <one line>
```

Inline form also accepted: `Q1: <q> — A: <a>` (em dash, en dash, or ` - `).
A question with no answer doesn't count toward the 3. `Asked by:` /
`Answered by:` lines are attribution metadata, not Q/A content.

## Usage

```
clarify-gate <brief-file> [--json]
# exit 0: pass (gate / waiver / short lane)
# exit 1: gate failed
# exit 2: usage / file error
```

`~/workspace/full-send/brief-lint.sh` shells out to the release binary at
`target/release/clarify-gate` (falling back to `target/debug/` and PATH).
If the binary is missing, the lint **fails closed** — build it:

```
cd ~/workspace/clarify-gate && cargo build --release
```

## Dossier methodology

The gate is bolted onto the dossier methodology as **Phase 0: BRIEF
CLARIFICATION GATE** (`~/workspace/dossier-methodology/DOSSIER-METHOD.md`):
gate output feeds Phase 1 directly — answered questions become intake
constraints; unresolvable ambiguities become initial research questions
graded unknown.

## Tests

```
cargo test        # 20 unit tests: durations, sections, gate forms,
                  # placeholders, waiver, end-to-end verdicts
```

Acceptance fixtures live in `demo/`: gate → pass, no-gate → fail, waiver →
pass, short → pass, plus `rt6-env-adjudication.gated.md` — the real
wave-45 brief run through a 3-question gate round as the demonstration
(original brief untouched; it fails fail-closed with no estimate section).
