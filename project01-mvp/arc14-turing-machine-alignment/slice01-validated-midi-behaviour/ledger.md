# Validated MIDI behaviour — acceptance ledger

Opened2026-10-29 before implementation. Nine open rows. Authority: Arc14 plan,
all18-ID arc ledger, directive15 as acknowledged by CDC and current cc-prompt.md.
CC results are attested/proposed; CDC independently verifies. Initial pass,0/5
corrections executed. No arc finding is closed merely by opening this slice.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| V-01 | Quantizer returns only nearest valid scale/range intersection notes and rejects empty candidates atomically | C-major61..64 and60..61 bounds, lower ties, all256 DACs; empty intersection and root/scale/range joint edits | correctness-grade | TM-08 | open | — | Shared standalone/rack validation; no clamp back out of scale |
| V-02 | MIDI note/range boundaries are checked and note zero works through the actual rack sink | Reversed/>127/raw255/zero-only and velocity boundaries; facade-to-MIDI bytes | correctness-grade | TM-09/10 | open | — | Invalid legacy setters preserve old state; checked methods explain rejection |
| V-03 | Every public probability entrypoint prevents non-finite state without changing valid finite semantics | NaN and both infinities at constructor/setter/modulation/engine/rack; exact prior-state and seeded continuation | correctness-grade | TM-13 | open | — | Legacy finite clamping and current random law stay |
| V-04 | Public register taps cannot perform out-of-bounds shifts | Checked17/24/usizeMAX errors, legacy fallback and all valid1..16 tap values | correctness-grade | TM-14 | open | — | Fixed DAC semantics belong02; this row only bounds existing helpers |
| V-05 | Direct MIDI notes are released on their original channel after channel changes | Production generic wrapper recording bytes after tick/channel/cleanup and next tick | correctness-grade | TM-11 | open | — | Active(channel,note); selected channel applies to new messages |
| V-06 | Failed direct-wrapper sends retain exactly the cleanup state that remains active | Failed Note Off then successful retry; failed Note On and CC-after-Note-On cases | correctness-grade | TM-12 | open | — | Existing engine advancement on send failure is explicit |
| V-07 | Validated configuration composes with actual rack edits, observation, save and ongoing/reloaded MIDI | Core/facade default/no-graph paths; joint spawn, no orphan/rejected-edit preservation, nonempty continuation/fresh replay and stop/unload cleanup | correctness-grade | Arc14/01 integration; TM-08–14 | open | — | Same owner, no tick to acknowledge edits; save is configuration, not checkpoint |
| V-08 | Current documentation teaches checked APIs and the real production-wrapper example runs | Build/run shipped recording-sender example; exact nonempty Note On/Off/cleanup, current docs/API attribution review | polish | TM-18 affected | open | — | No endpoint; remaining hardware-model explanations owned02/03/04 |
| V-09 | Candidate meets native gates and preserves scope/history/feature boundaries | Full prompt matrix, source/diff review, pure dependency tree, explicit scoped commits and complete row/bubble-up report | serious | Framework; arc quality contract | open | — | Preserve restricted RT failures and authorized unchanged host retry |

## CDC pre-fix reproduction —2026-10-29

Stable source095494e; temporary copies of the existing audit probe, not new probe
infrastructure. Required original audit prose706lines and named source definitions
were read.14 source/test hashes match audit manifest; initial15/15 assertion failed
because Cargo.lock differs. Git diff proves only the accepted facade ron dependency
edge differs; Turing dependency versions/source remain unchanged. No audit input or
production file was modified. The failed identity assumption remains disclosed.

Temporary replay home:
`/var/folders/dt/kc8ndn6d3kx8c1jnxr05drsh0000gn/T/oxurack-arc14-cdc-pre01-wvefavry/`.
Copied existing evidence/probe there, replacing only absolute source-root paths
with S, retaining its lock; CARGO_TARGET_DIR=S/target. Both
`cargo run --locked --offline --manifest-path <copy>/probe/Cargo.toml --bin oxurack-tm-audit-probe`
and the same command `--bin midi_probe` exited0. The latter compiles the unchanged
production wrapper against the existing audit recording/failing sender.

Observed TM-08:C-major61..64/DAC0 returns61, expected62. TM-09:72..60 panics,
200..255 returns200, Scale chromatic quantize255 returns255. TM-10:0..0 returns1.
TM-13:engine NaN setter/output both remain NaN. TM-14:feedback17 and DAC24 panic.
TM-11:actual messages [144,65,26] then [129,65,0], wrong release channel1.
TM-12:cleanup failure then successful retry leaves only initial [144,65,26].
These are reproduced defects, not repair acceptance; other hardware probes in
that existing program remain future-slice evidence and do not authorize changes.

## CC execution notes

CC records actual bounded pre-edit reads/source identity/contract readback here,
then commands/exits/failures, exact per-row proposed proof and source/planning
commits. No result is prefilled. Record any conditional read not applicable and
why; no retrospective/backdated intake claim. Current source pin must be checked.
