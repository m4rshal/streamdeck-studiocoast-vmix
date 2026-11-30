# QA status

Snapshot: 2026-11-30 (JST). Results below distinguish user-reported checks from source checks and outstanding validation. They do not represent a full regression suite or a release certification.

| Area | Result | Evidence |
|---|---|---|
| Phase 5 Overlay Program red, vMix-side follow, competing input amber, All Off | PASS | User-reported Phase 5 QA |
| Tally press modes, simultaneous Program/Preview purple | PASS | User-reported Phase 5 QA |
| Action/Feedback separation | PASS | User-reported Phase 5 QA |
| Multiple functions, delay, repeat prevention, other-key operation | PASS | User-reported Phase 5 QA |
| Title mode and existing profile compatibility before UUID migration | PASS | User-reported Phase 5 QA; not applicable to new UUID migration |
| NIC persistent name, continuous scrolling, fixed status overlap correction | PASS | User-reported check after a28ae92 |
| Namespace UUID uniqueness and manifest/Rust registration | PASS | Static check, 65 actions at 579193e |
| Windows Release build | PASS | User-provided compiler output |
| Windows PackOnly and package creation | PASS | User-reported success after c7778df |
| Clean installation from new package | Pending | Not separately verified |
| Existing profile/global settings migration | Not implemented | New UUID is incompatible without migration |
| Latest complete workspace test suite | Not independently verified | Build success is not a full test report |
| macOS runtime and distribution | Pending | Not tested in current QA |

## Open audio observation

User observed vMix UI around -36 dB while Stream Deck showed around -40 dBFS. No calibration offset or sampling change has been applied. Compare a steady test tone at several levels, record the corresponding XML meterF1/F2 values and compare the same source/channel, then compare transient signals. Determine whether the discrepancy is systematic or caused by cadence/peak behavior before changing conversion or polling. Verify Master and Bus A independently.

## Next checks

- Fresh package install: new category, 65 actions, PI, connection, keypad and encoder.
- Confirm action settings persistence and restart behavior under the new UUID.
- Audio Control: live dBFS, stereo, peak/clip hold, coarse/fine rotation, mute and reconnect.
- Network Monitor: long/short names, offline/virtual status, switching and pinned NIC.
- Long-duration operation, connection interruption/recovery and command failure handling.
- Migration and rollback on a duplicate profile, not a live production profile.

## License packaging

Project notices are now copied by all documented packaging/install paths. Repack and inspect the archive; runtime packaging verification and complete dependency/asset license audit remain pending.

## Phase 7 — Countdown / Media Control

User-reported hardware QA, 2026-11-30 JST, implementation 579193e: **20/20 PASS**.

| ID | Check | Result |
|---|---|---|
| CD01 | Default 05:00 | PASS |
| CD02 | Rotate ±30 s | PASS |
| CD03 | Held rotation ±5 s | PASS |
| CD04 | Start / Pause / Resume | PASS |
| CD05 | Touch reset | PASS |
| CD06 | Long touch restores default | PASS |
| CD07 | Warning / Critical / DONE | PASS |
| CD08 | Continues while vMix disconnected | PASS |
| CD09 | Continues after page change | PASS |
| MC01 | Input selection and time display | PASS |
| MC02 | Push switches Remain / Position | PASS |
| MC03 | Display toggle leaves transport unchanged | PASS |
| MC04 | Rotate ±5 s seek | PASS |
| MC05 | Held rotation ±1 s seek | PASS |
| MC06 | Held rotation does not toggle display | PASS |
| MC07 | Touch Play / Pause | PASS |
| MC08 | Long touch Restart | PASS |
| MC09 | Repeated rotation and seek bounds | PASS |
| MC10 | Offline command suppression | PASS |
| MC11 | Multiple target / unsupported input rejection | PASS |

Audio: user reports visual agreement with steady sine wave (provisional PASS); transient response remains unverified.

## Phase 8 — Conditional Function / Execution Guard (pending)

- Legacy sequence, delays and independent keys; same-key repeat suppression.
- True executes, false skips or aborts; missing input or unavailable state aborts.
- FUNCTION ER and timeout stop subsequent steps; unrelated key response cannot satisfy the guarded command.
- Optional postcondition success and timeout; state already matching is accepted.
- Multi-instance partial failure; other targets continue; no automatic retry or rollback.
- Existing Encoder rapid rotation and XML polling regression; connection recovery after missing FUNCTION reply.
- Added predicate and mock reply-correlation tests; execution/build not verified here.
