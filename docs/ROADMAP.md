# Roadmap

Proposed priorities, not release commitments.

| Priority | Work | Goal |
|---|---|---|
| P0 | Fresh Windows package installation QA | Verify the new UUID in Stream Deck |
| P0 | Audio Control measurement QA | Resolve reported UI/dBFS discrepancy |
| P0 | Profile/global settings migration | Preserve existing configurations safely |
| P0 | Dedicated Cue Control | Event cue operations |
| P0 | Custom Countdown | Dedicated adjustable countdown |
| P1 | Integrated Media Control | Consolidate media operations on an encoder |
| P1 | Conditional function execution | Advanced automation |
| P1 | Command failure detection and recovery | Stronger operational reliability |
| P2 | Auxiliary Mix overlay feedback | Subject to API/state availability |
| P2 | Failover and long-duration qualification | Mission-critical operation |

The intended six-encoder layout is Master Audio, Bus A Audio, Network Monitor, Cue, Custom Countdown and Media Control. Existing countdown keypad and media encoders are not equivalent to the dedicated planned actions. Packet-loss monitoring is a possible later network layer; not a current requirement for throughput monitoring.

Basic switching is already usable; advanced event integration and execution guarantees remain incomplete.
