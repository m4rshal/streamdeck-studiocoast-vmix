# Phase 8 QA / 8.1 follow-up

Reported real-device QA: 18 PASS, 1 FAIL, 3 deferred. CF01–08 PASS; EG01,04–08 PASS (EG01 reused CF01); EG02/03/09 deferred; RG01/03/04/05 PASS, RG02 FAIL.

vMix 29.0.0.48 returned FUNCTION OK Completed for QAInvalidFunction. ER and missing-response tests require mock injection. EG07/08 physical-operation results passed; packet capture was supplemental, not proof of physical presses or error attribution.

RG02: intermittent OFFLINE on native vMix operation (twice, self-recovers); Audio Control GAIN display does not follow external fader. Phase 8.1 adds observed fader feedback, missing-target guard, disconnect cache reset, FUNCTION diagnostics, and mock timeout/isolation coverage. OFFLINE root cause remains unconfirmed; do not suppress true disconnects. Local fader prediction is retained briefly (250 ms) to avoid fighting rapid encoder turns. Build and hardware retest pending.
