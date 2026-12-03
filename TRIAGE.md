# Triage

Stage 7. One row per request after the person has used the build: a bug, a change, or a new idea, in the person's own words. Rows are numbered T1, T2 and so on, and each commit that answers one names it ("Fix the timer reset (T4)"). `C4 Verify against hand-computed cases`.

Compare at least one result with a case worked out by hand. **Severity** is *blocks use*, *wrong*, or *wanted*. **Cost** is the agent's estimate. **Disposition** is *done*, *open*, *declined* (with the reason), or *try* (built on a branch and published as a TRY commit that says how to undo it).

| # | Request, in the person's words | Expected | What happened | Severity | Cost | Disposition |
| --- | --- | --- | --- | --- | --- | --- |
| T1 | "when you click done it closes a tab. So if I'm trying to click done on multiple in a row I have to open the tab over and over" (an athlete, via the person, 2026-12-03) | A circuit opened to check its items stays open while each Done is tapped | Each tap redrew the screen and every circuit closed again | wrong | small | done: the page keeps a circuit the athlete opened open when it redraws; browser check `after one Done the circuit is still open for the next`, seen failing without the fix |
