# Changelog

The manifest remains 0.2.1.0. The entries below describe development changes, not published releases or new version numbers.

## Unreleased

- Add per-step execution conditions, skip/abort, correlated FUNCTION replies and optional postcondition verification; stop affected target on failure without retry.

- Add local Custom Countdown and single-target Media Control encoders; preserve existing dials. Built-in Cue Control excluded from scope.

- Retained upstream copyright, added fork attribution and included project license/notice files in packaging and local install paths; third-party audit remains open.

- Migrated plugin and all 63 action UUIDs to com.m4rshal.vmix (d5090ad). Existing profiles require migration.
- Added Windows-only staged manifest packaging and PackOnly (c7778df); Windows package creation reported successful.
- Network Monitor: physical NIC default, virtual opt-in, persistent alias, continuous one-way scrolling and fixed status masking (128e917, a28ae92).
- Added Audio Control and encoder gesture handling, shared stereo XML samples, dBFS display, peak/clip hold and coarse/fine volume adjustment.
- Added ordered feedback rules, authoritative main overlay preview XML state and Input Loop feedback for script flags.
- Added configurable Input Tally press mode, independent Action/Feedback, multi-function sequences and delay, repeated-press prevention.
- Improved overlay feedback and keypad appearance customization.

Known limitations and verification status: [QA](docs/QA.md). Build and distribution: [Build](docs/BUILD.md).
