# Bounded development loops

The [coordinator skill](../../tools/loops/SKILL.md), routed by root `AGENTS.md`, uses the current coding-agent session to synthesize and execute task-specific workflows. Four leaf workflows cover focus research, Rust mechanics, European station artwork and rejected-draft cleanup. The command-line helper validates dependencies, enforces task/attempt budgets, records evidence hashes, runs fixed Rust gates and holds artwork for owner review. It does not run models or continue after the agent session ends.

## Run and resume

Python 3.11+ runs the coordinator and cleanup. The artwork packet helper also needs Pillow (`python3 -m pip install -r tools/loops/requirements.txt` in a development environment). These are development tools, outside the Rust app and its Cargo build.

```sh
python3 tools/loops/loop.py init tools/loops/first-journey.json test-results/loops/first-journey
python3 tools/loops/loop.py next test-results/loops/first-journey
python3 tools/loops/loop.py status test-results/loops/first-journey
python3 -m unittest discover -s tools/loops/tests -v
```

Ask the coding agent to “continue the development loops in `test-results/loops/first-journey`.” It reads the skill and next task, performs the work, then records evidence with `finish`. The first plan permits two tasks and two attempts per task. An existing run cannot be reinitialized to reset its budget. `begin`/`finish` manage state; `next` and `status` only inspect it. Resuming an interrupted running task retains its attempt count. A later explicitly requested run can use a fresh, bounded plan for remaining tasks.

Plans and run records are development artifacts, not in-app task persistence. Run state and check logs live under ignored `test-results/`; lasting contracts and checkpoint evidence remain in the relevant docs. Keep a copy of a run's plan/state with its handoff if it must survive workspace cleanup. The ledger coordinates one session; it is not a sandbox or a scheduler service.

Art jobs stop at `awaiting_owner`. After actual owner feedback, the agent records `accept`, `revise` or `reject` with a note. Unrelated ready work may proceed while art waits. Cleanup accepts only explicit owner-rejected, unchanged curation PNGs, scans consumers and defaults to a dry run. It retains prompts, hashes, decisions and deletion history. `--apply` is an explicit destructive action and still follows the environment's execution permissions.

## Why this shape

- [OpenAI Agents SDK repository](https://github.com/openai/openai-agents-python/blob/main/AGENTS.md) routes repository policy to focused skills and verification. We use that separation, with the skill under `tools/` because this workspace's `.agents/` directory is read-only.
- [Anthropic feature-dev](https://github.com/anthropics/claude-plugins-official/blob/main/plugins/feature-dev/commands/feature-dev.md) composes discovery, implementation and review into one workflow. We retain the phase separation while using this owner's existing authorization and local delegation boundaries.
- [Anthropic skill-creator](https://github.com/anthropics/skills/blob/main/skills/skill-creator/SKILL.md) improves a reusable procedure from actual evaluation and human feedback. Our art loop similarly produces a reviewable batch and incorporates owner decisions before another pass.

No runtime service or graph framework is needed for this small dependency graph. New workflows require a concrete recurring need; improve these against recorded failures before adding more layers.

The [asset pipeline review](../reviews/2026-12-04-asset-pipeline.md) identifies a current limit: these tools coordinate draft preparation and curation, but do not yet provide editable production masters, validated runtime manifest binding or reliable precise image edits. The artwork workflow now distinguishes composition selection from named production/repair tasks. Do not treat this procedural improvement as an implemented asset editor or automatically approved production pipeline.

## Order and future loops

Polish the direct London → Lille journey first: a coherent departure, optional map/progress, sustained country, scenic stopping and an identifiable arrival. Use the current official reference assets and deliberate replacements only where that trip needs them. Additional European city packets, branches and creative event pools require a later scope decision after this acceptance gate. The separate [proposed improvements](../features/PROPOSED_IMPROVEMENTS.md) are not scheduled roadmap work.

The [animation refinement workflow](../../tools/loops/workflows/animation.md) is planned for a later mechanics task. It refines acceleration, braking and the relationship between train, mechanisms and rails to convey heft, using fixed asset revisions and before/after native clips. It is not active in the first run.

Better asset-library tooling is also queued. Its concrete requirements are a visual browser/contact sheets, stable asset IDs, versioned source/export paths, hashes, lifecycle decisions and dependencies, plus registration/mask metadata tied to the same revision. Reuse the regional `assets.toml` records rather than inventing a second asset identity system. Keep generated sources and review evidence separate from active exports; preserve provenance when rejected binaries are removed. Mechanics should evolve independently around those assets. Evaluate a dedicated local browser/catalog against these requirements after the direct route, before building a larger custom manager.
