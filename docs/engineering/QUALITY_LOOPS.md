# Quality-driven development loops

Each specialist loop works against a small versioned quality contract. Its job is to remove named defects and demonstrate the result, within a task/attempt/time budget. The delivery coordinator selects ready work across these loops and checks the assembled journey. Owner artwork acceptance remains separate. This is implemented in the existing Python developer coordinator; presentation/domain logic stay Rust-native. No model runner, additional service or parallel agents were introduced.

## The review cycle

1. Read the pinned contract, reference pack, current candidate and previous findings. State the single defect/change being attempted and what must remain stable.
2. Produce one candidate within its existing generation/repair budget. Keep source, export, registration/masks, mechanics and evidence separately versioned. A new attempt does not replenish generation calls.
3. Enter a deliberate review pass after implementation. Reopen the actual files and relevant native evidence, then assess every criterion against the pinned references. Record reviewer identity honestly: a second pass by the same agent is not an independent reviewer. Subagents are not required or implicitly authorized.
4. Technical checks, visual judgment and assembled-scene checks each have their own findings. A test log cannot establish a painted join; a still cannot establish motion. Failures name a stable defect, an exact evidence location and a specific next repair. Untested checks name the missing prerequisite.
5. `finish` validates evidence and executes existing fixed mechanics checks. Only all-pass quality results can complete an opted-in task. Artwork then enters `awaiting_owner`; internal review never grants owner approval. Other approved ready work continues around that wait.
6. Repair a failure within the remaining attempt budget. The same failing criterion/defect set on two consecutive reviewed attempts stops for a change of method. Missing evidence blocks completion. Budget exhaustion stops the task. Do not lower the standard or create fresh budgets to keep trying.

Review the scene together after leaf work: train/rail contact, ground support, depth and light, UI occlusion, pause/resume, relevant crops and long motion. Passing individual assets does not accept the integrated game. No scalar average can compensate for one failed required criterion. The delivery selector continues to report `delivery_accepted: false`; integrated owner acceptance is not implemented as an automatic vote.

## Contract and report files

A plan task opts in with:

```json
"quality": {
  "contract": "docs/art/quality/terrain-pair-v1.json",
  "review": "test-results/loops/APPROVED-RUN/pair-review.json"
}
```

The schema-1 contract names an ID, positive integer version, scope, references and criteria. References have repository-relative paths, exact SHA-256, a purpose and one role: `style-reference`, `constraint` or `negative-example`. A negative example explains a defect; it must not become the target. Each criterion has a stable ID, `technical`/`visual`/`integration` group, observable requirement and a list of required evidence kinds. Supported kinds: `inspection`, `native-still`, `native-motion`, `test-log`, `measurement`. All listed kinds are required for a pass.

The report has schema 1, the exact `contract_sha256`, an honest `reviewer`, hash-bound candidate files and exactly one check per criterion. Each check records `pass`, `fail` or `not_tested`, a concrete `finding` and `evidence` records. Each evidence record has `path`, `sha256`, `kind` and an exact `locator` (pixel/region, log lines, clip time interval, or measurement keys). A fail additionally needs a stable `defect` and actionable `repair`; an untested check needs a concrete unblock action in `repair`. Empty evidence is allowed only for untested checks. Reports contain no field granting art approval.

Run a standalone comparison validation with:

```sh
python3 tools/loops/quality.py docs/art/quality/terrain-pair-v1.json docs/art/quality/terrain-baseline-2026-12-04.json
```

Exit 0 means all declared criteria pass and evidence hashes/structure validate; 1 means a valid review records failure/untested work; 2 means invalid/stale/missing evidence or contract. This verifies declared evidence integrity, not the truth of visual judgment. A reviewer could mislabel evidence; the tool cannot independently authenticate a motion clip, assess taste or prove a screenshot came from a particular binary. Capture manifests, actual inspection and owner review supply that accountability.

The coordinator pins contract bytes at run initialization and rechecks reference/candidate/evidence hashes at finish. Contract changes require a new version and explicitly scoped future work; changing a requirement mid-attempt is rejected. Report and contract snapshots are retained per attempt alongside existing evidence. A quality-gated owner acceptance also revalidates the unchanged passing report/candidate. Keep referenced files available; an unavailable image is not a pass.

### File relocations after review

Moving an asset package can invalidate the paths in a pending review without changing its images. Do not overwrite the old report, loosen hash checks, restore duplicate asset folders or create a fresh attempt just to repair paths. Use an explicit reconciliation with the recorded relocation table:

```sh
python3 tools/loops/loop.py relocate-review RUN TASK \
  --relocations assets/art/migrations/2026-12-04-london-layout/relocations.json \
  --study-before assets/art/migrations/2026-12-04-london-layout/departure-study-before.json \
  --review RUN/NEW-REVIEW.json \
  --note 'Verified package relocation; original findings and owner wait retained.'
```

This command is limited to quality-gated `awaiting_owner` tasks. It checks the original report against its finished hash and the contract against its run pin, then writes a new report and archived relocation evidence. Source images, exports and review evidence must retain their exact reviewed bytes. The optional `--study-before` adapter permits only `master` and layer `path` substitutions in a schema-1 diagnostic departure study, checked against a hash-verified original; every referenced source/export is also rechecked. Any geometry, camera, label or image change needs a fresh review. Other changed metadata formats are unsupported and fail closed.

The original report, task definition and evidence remain traceable. The pending task uses the new report and relocated output paths; status and attempt counts stay unchanged. Its future owner decision revalidates the new exact report. Findings describe the original inspected scenes and retain their native capture limitations. Reconciliation grants no artwork acceptance and performs no new visual judgment. Chained relocations are deliberately unsupported until separately reconciled. [First relocation checkpoint](../testing/releases/0.1.0/RELOCATED_REVIEW_CHECKPOINT.md).

## Adoption and boundaries

Existing plans/ledgers remain compatible and are not retroactively relabelled accepted. New or revised visual deliverable tasks should declare a quality contract. Standard authoring and baseline diagnosis are different deliverables from making artwork pass: a diagnostic task can finish after truthfully establishing a failed baseline, while that candidate remains unaccepted. A production task uses the quality field and cannot finish on that failed report.

Start with the [terrain-pair standard](../art/quality/TERRAIN_PAIR.md). Prove one pair before broad regional production. Later contracts can cover movement, UI or regional variety using the same mechanism. Each needs its own concrete evidence, suitable references and approved bounded scope. This does not schedule future features or extend the current 04:20 UTC work window. Precise repairs still need a tool/master that can preserve intended pixels; repeated broad regeneration is not a substitute.
