# TEST BRIEF: long lane, no gate, no waiver (expect clarify-gate FAIL)

## Estimated duration

>2 h

## Mission

Rebuild the index from scratch and verify every shard.

## Repos / paths

~/workspace/indexer/

## Done-state (with evidence)

Index rebuilt; shard checksums match manifest.

## FORBIDDEN GIT OPS (non-negotiable — survives any mission pressure)

- `git reset` — NEVER: destroys uncommitted work across the whole tree.
- `git stash` — NEVER: parks work where resets/concurrent lanes can lose it.
- `git clean -f` — NEVER: deletes untracked fixtures/evidence.
- `git push --force` — NEVER: rewrites shared history.
- History rewriting — NEVER: `git rebase`, `git commit --amend`.

GM_PACK: off
<!-- justification: synthetic WO-CLARIFY demo/acceptance brief, not a real dispatch -->
