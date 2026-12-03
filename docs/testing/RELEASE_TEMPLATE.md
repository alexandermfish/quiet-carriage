# Release <version> test record template

Create `releases/<version>/PLAN.md`, `USER_TESTING.md`, and `RESULTS.md`. Keep the shared [testing standard](README.md) as the policy source.

## PLAN.md

- Release owner and candidate identifier:
- Product promises and changes since the previous release:
- Explicit exclusions:
- Supported environments: exact OS/desktop/session, scale, monitors and runtime:
- Risks and changed areas requiring regression coverage:
- Automated commands and expected observable outcomes:
- Mandatory acceptance cases: stable ID, setup, action, expected outcome, evidence required:
- Failure/recovery and exploratory cases:
- Accessibility, performance and distribution checks; budgets where relevant:
- User-testing scope and recruitment target:
- Release gates and any approved, justified scope exceptions:

## USER_TESTING.md

- Research questions and intended participant profile:
- Target and actual participant count; recruitment status:
- Consent, optional recording, data storage/deletion:
- Build, desktop environment and session duration:
- Goal-based tasks with expected outcomes (facilitator only):
- Task record: participant alias, task ID, unaided/assisted/failed, elapsed time, help, observations, confidence 1–5:
- Debrief questions:
- Findings: observation/quote, interpretation, impact, action/issue, retest:
- Limitations and unresolved questions:

## RESULTS.md

- Status: checkpoint / candidate / released:
- Exact version, commit/patch or artifact hash, date and tester:
- Environment matrix and evidence links:
- Automated runs: command, build, result, output or CI link:
- Desktop acceptance: case ID, environment, PASS/FAIL/NOT_TESTED/NOT_APPLICABLE, notes/evidence:
- Recovery, exploration, accessibility, performance and distribution results:
- User-testing summary and findings link:
- Defects by impact, owners, disposition and retests:
- Gate decision, owner/date, remaining work and limits on claims:
