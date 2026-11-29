# Slice02 CDC retrospective

The library boundary is useful: direct screen/input APIs replaced ordinary raw-PTY/menu machinery without a new launcher framework. The shared assertion rules needed more engineering than the initial port supplied. Loose historical matches and cursor-row assumptions survived early green tests; independent source review found them. Literal controls and submitted-response/empty-buffer fences now discriminate those failures.

Execution overhead was disproportionate. Repeatedly discovering one stale predicate or redundant closure after another gate cycle delayed a bounded replacement. A complete caller/predicate pass and Clippy before the final functional family are cheaper than repeated provisional freezes. The packet should remain small but prescribe the observed normal/continuation/menu input forms from the start. Passing library calls alone do not establish a sound oracle.

The initial correction used a noncanonical filename; its immutable path is preserved, and correction02 uses cc-prompt-iterationNN.md. A broad formatter suggestion was rejected by auto-review and safely replaced with scoped formatting. These are process findings, not reasons to weaken validation or start a methodology project.

Carry forward the source-qualified FileExists gap and the net-source-size fact honestly. Scope visual defects and native/human claims stay with their owners. Root authorized a fresh selected CC for03 to reduce accumulated UI-context errors; use the already collected support/caller evidence and a cohesive source packet. No extra research, framework or role change is recommended.
