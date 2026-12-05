---
name: loops
description: Coordinate bounded Quiet Carriage development runs, generating task-specific workflows for focus research, Rust mechanics, European station artwork and rejected-asset cleanup. Use when asked to let the project work autonomously or continue its development loops.
---

# Project loops

The current coding-agent session is the coordinator. Use its existing tools; the helper does not launch another model, create a daemon or grant delegation permission. Follow root `AGENTS.md` and the user's latest scope. Repository paths below are relative to the checkout root.

## Delivery session above child runs

For an owner-authorized ongoing delivery window, read `tools/loops/delivery-session.json` and run `python3 tools/loops/delivery.py tools/loops/delivery-session.json` first. This read-only selector checks the absolute deadline and all listed child ledgers. Resume a running attempt anywhere before starting fresh work. A completed child batch or an artwork owner wait is not a global stop while another approved child task is ready. Execute the selected task through the existing `loop.py` commands; select again after completion. The observed failure on 4 December was stopping the scheduler when one child batch ended despite known independent delivery work.

The session file lists approved runs; it cannot create tasks or reset child budgets. Add a new bounded plan only for a newly authorized objective, as with the owner's later terrain/repetition requests. Do not silently expand scope or keep adding runs when a budget ends. If no approved work remains, report concrete owner/external checkpoints or integrated review needs. Do not claim the game accepted because child tasks passed. At the absolute deadline begin no new work, finish existing verification safely, write the handoff and pause the observed scheduler.

The Codex app heartbeat is the execution/wakeup mechanism; `delivery.py` is a selector, not a model runner or daemon. When ongoing work is authorized, target the heartbeat at the delivery session rather than at an exhausted child run. Preserve its observed ID, cadence, thread and deadline. The desktop app and computer must remain running. One-shot native captures now have owner authorization from the screenshot request; each must exit, and longer live previews/interaction remain distinct checks.

## Start or resume

Use `python3 tools/loops/loop.py status RUN` for an existing run. To start the agreed first journey, use:

```sh
python3 tools/loops/loop.py init tools/loops/first-journey.json test-results/loops/first-journey
```

For another approved objective, create a small plan with the same format, choosing tasks and dependencies for that objective. This is the higher-level planning step: synthesize a concrete child workflow from the relevant template and actual project context. Keep the original objective and acceptance criteria in the plan; do not expand the product roadmap. Plans contain a task budget, attempt limit, contexts and required outputs. The helper validates the dependency graph and writes a `workflow.md` for each task.

## Execute the loop

1. `next RUN` returns a ready task or an explicit stop reason. `begin RUN TASK` claims it and charges an attempt. Read that task's generated `workflow.md`, its selected [workflow](workflows/) and relevant source documents.
2. Complete that task with the available tools. Follow the workflow's generation/repair limits. Keep a short evidence file with actual results, failures and unavailable checks. Research evidence needs source URLs and limitations; visual evidence needs actual inspected exports or captures.
3. `finish RUN TASK --evidence PATH` verifies required outputs. Mechanics tasks also run the fixed Rust verification gate independently. A failed gate queues another bounded attempt; after the attempt limit the task fails. Resume an interrupted running task within the same attempt rather than resetting its allowance.
4. Inspect `status` and repeat `next`. An artwork task enters `awaiting_owner` even if technical checks pass. Continue unrelated ready tasks while it waits. Only after an explicit owner decision use `decide RUN TASK --decision accept|revise|reject --note TEXT`. Accepting a study permits the next production task; it does not approve an assembled scene.
5. Stop at the run's task budget, exhausted retries, an unresolved dependency, or a required human checkpoint. Report completed work, evidence and the next ready work. A stopped session is not an unattended background process. Do not reset budgets or fabricate approval to keep running.

`block RUN TASK --note TEXT` records a concrete external blocker. Fix it when possible; reporting a blocker alone does not authorize abandoning independent work. Retry a blocked/failed task only when the user requests it, using `retry RUN TASK --note TEXT`; the attempt limit still applies.

After an authorized file relocation, a pending quality review can be reconciled with `relocate-review` using the [explicit relocation checks](../../docs/engineering/QUALITY_LOOPS.md#file-relocations-after-review). Preserve the old report, status and attempt budget. This command verifies moved bytes and narrowly supported path-only metadata; it does not approve art or refresh changed content.

## Select one workflow

For newly scoped visual deliverables, use the [quality review contract](../../docs/engineering/QUALITY_LOOPS.md) and declare `quality.contract`/`quality.review` on the plan task. Reopen outputs in a separate review pass, compare each required criterion against pinned references and record current file hashes, concrete findings and repair actions. Existing plans remain compatible; do not rewrite old acceptance or budgets. Failed quality reviews retry within the task's attempt limit; untested gates and repeated identical defects stop for evidence or a change of method. All-pass artwork still awaits owner acceptance. Completing a baseline diagnosis is distinct from producing passing artwork.

- [Focus research](workflows/research.md): a specific evidence question and an actionable, qualified mechanics brief.
- [Mechanics](workflows/mechanics.md): one Rust behavior with observable acceptance criteria and native verification where relevant.
- [Artwork](workflows/artwork.md): a researched city/station or connection; bounded candidates and manual curation.
- [Cleanup](workflows/cleanup.md): explicit rejection decisions and reference-aware draft cleanup.

Reuse an existing workflow before creating another. Improve a workflow only in response to a demonstrated failure; retain the failure and the change in the run evidence. The controls here are workflow checks, not filesystem isolation. Preserve existing work and never claim participant results or owner art approval from automated checks.

## Direct route first

Polish the single London → Lille trip before adding cities, branches or creative event pools. Use the existing art wherever possible; curate the destination assets the direct trip actually needs. [Animation refinement](workflows/animation.md) is a planned mechanics specialization after this gate. Asset-library tooling should reuse stable IDs and regional manifests; evaluate a dedicated browser/catalog once concrete library needs justify it. Keep source art, export revisions, registration/masks, mechanics and review evidence separately owned so behavior can expand around stable art. [Proposed improvements](../../docs/features/PROPOSED_IMPROVEMENTS.md) are review material, not authorization to expand a run.
