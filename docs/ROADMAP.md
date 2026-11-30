# Roadmap

Proposed priorities, not release commitments.

| Priority | Work | Goal |
|---|---|---|
| P0 | Fresh Windows package installation QA | Verify the new UUID in Stream Deck |
| P2 | Audio Control response QA | Steady sine wave visually matches; transient response pending |
| P0 | Profile/global settings migration | Preserve existing configurations safely |
| Out of scope | Built-in Cue Control | Use external event cue management |
| Done | Custom Countdown | User-reported hardware QA 9/9 PASS |
| Done | Integrated Media Control | User-reported hardware QA 11/11 PASS |
| QA | Conditional function execution | Per-step precondition, skip / abort |
| QA | Command failure detection and recovery | Correlated replies, timeout, optional postcondition |
| P2 | Auxiliary Mix overlay feedback | Subject to API/state availability |
| P2 | Failover and long-duration qualification | Mission-critical operation |

The intended six-encoder layout is Master Audio, Bus A Audio, Network Monitor, external/unassigned, Custom Countdown and Media Control. Existing countdown keypad and Position Dial remain compatible. Packet-loss monitoring is a possible later network layer; not a current requirement for throughput monitoring.

Basic switching is already usable; advanced event integration and execution guarantees remain incomplete.
