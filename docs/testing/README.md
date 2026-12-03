# Release testing standard

Every release needs evidence that its core promises work on the desktops we name, and that people can use them. Automated checks, desktop acceptance, and user testing answer different questions. A passing render capture does not establish interactive behavior or window layering, and a positive user interview does not establish reliable cleanup.

## Where records live

Keep the reusable policy here. Put version-specific material in `releases/<version>/`, using the shipped semantic version, for example `releases/0.1.0/`. This is a useful practice because it keeps expectations and evidence tied to the build that was tested. These are ordinary directories; they have no connection to the Subversion version-control tool.

Each release directory contains:

| File | Purpose |
| --- | --- |
| `PLAN.md` | Release scope, risks, supported environment matrix, acceptance cases and gates. |
| `USER_TESTING.md` | Participant profile, consent, tasks, measures, and findings. |
| `RESULTS.md` | Exact builds and environments, automated results, human results, defects, and release decision. |
| `evidence/` | Small, reviewed artifacts worth retaining, such as sanitized acceptance JSON. Link larger recordings or CI artifacts with their retention limits. |

Start from [the release template](RELEASE_TEMPLATE.md). Use a fresh directory for a patch that is shipped separately; reuse case IDs when behavior is unchanged and list the regression scope explicitly. Do not copy this entire policy into every version. Do not rewrite historical results to describe a newer build. Record retests against their new build ID and preserve the earlier failure.

## Tests required for each release

| Type | Question answered | Expected execution |
| --- | --- | --- |
| Build and static checks | Does the Rust application compile for every advertised platform? | Every PR and release candidate; lock dependencies. |
| Focused unit and integration tests | Do application-owned state transitions and boundaries behave correctly, including persistence/recovery when present? | Every PR; add cases for meaningful new behavior and bugs. |
| UI automation | Can a user perform essential UI tasks, and are errors honest? | Use native interaction automation where practical; otherwise record manual cases. Captures prove rendering only. |
| Real desktop acceptance | Do focus, z-order, desktop input, taskbar/Dock behavior, launch and quit work together? | Every candidate on each claimed OS/desktop/display-session combination. |
| Failure and recovery | Does partial startup, unavailable integration, abrupt termination and restart leave a usable desktop? | Every candidate for relevant failure modes; automate deterministic pieces. |
| Exploratory and compatibility | What happens with monitor changes, scaling, sleep, workspaces, unusual inputs, and longer use? | Risk-based session each release; specify coverage and time box. |
| Accessibility and usability review | Can keyboard users operate the core flow, read it, and recover from mistakes? | Each candidate; keyboard, visible focus, labels, contrast, scaling and relevant assistive technology. Automated checks alone cannot establish accessibility. |
| Performance and stability | Does the app remain responsive and reasonably light during ordinary work? | Record idle CPU/memory, startup, and a sustained run on a named machine. Set budgets before testing when performance is a release promise. |
| User testing | Can intended users understand and use the actual experience without coaching? | Each feature release, and fixes affecting important interactions. For a narrow patch, document why targeted verification or prior findings suffice. |
| Distribution and upgrade | Does the actual artifact launch, retain expected data, and uninstall/exit cleanly? | Each distributed candidate on supported platforms; test upgrade when a previous release exists. |

For the current scene, use the measurable [frontend performance contract](PERFORMANCE.md).

Scope tests to risk and actual changes. Do not add tests that merely reproduce implementation details. When native adapters exist, test their observable contracts. Test new session/timer/blocking/fullscreen behavior when it enters a release; those are outside 0.1.0.

## Environment and evidence rules

Record the release version, commit, dirty-tree or patch identifier, artifact/checksum, tester, date, OS build, desktop/compositor version, X11/Wayland session, whether the app uses native Wayland or XWayland, display scale and monitor layout. Note relevant GPU/runtime details for rendering failures. Link commands and their outputs or CI runs. Automated tests run on a different candidate must be rerun or explicitly justified.

Use `PASS`, `FAIL`, `NOT_TESTED`, or `NOT_APPLICABLE` per case. Explain `NOT_APPLICABLE`. An environmental failure is blocked work recorded as `NOT_TESTED`, with its cause; it is not a pass. Separate observations from hypotheses and automated evidence from human observations. A build check is not a runtime pass. An active adapter status, when hosting is implemented, is not proof of correct desktop layering.

Only claim the platform combinations that passed real desktop acceptance. Record unsupported environments as exploratory. Do not generalize one Plasma session into all Linux/Unix support. Extra monitors or desktops created after launch need explicit coverage before claiming dynamic support.

## User testing method

For an early feature release, aim for 3–5 people who resemble the intended users, including someone unfamiliar with the build and different desktop/access needs where feasible. This is formative qualitative work; it cannot establish a population success rate. If fewer participate, state the limitation. Do not fabricate recruitment or findings.

Explain what is being evaluated, obtain consent, and let participants stop. Use supplied sample notes rather than private work. Obtain separate consent for recording; record no credentials or unrelated desktop contents. Use participant aliases in committed findings and agree where recordings live and when they are deleted. Do not commit raw identifying data.

Give a goal, not click-by-click directions. Observe silently until assistance is needed, then record the assistance. For each task, capture completion unaided/assisted/failed, elapsed time as descriptive context, mistakes, confusion, and a short confidence rating with a consistent scale. Ask what they expected before explaining the intended behavior. Keep quotations distinguishable from the observer's interpretation.

Summarize repeated issues, their impact, and what changed or remains open. Retest any fix that changes the core flow. User testing complements acceptance testing and cannot waive behavior that violates the release contract, inaccessible exit, stolen focus or a broken desktop. Temporary notes must be labelled honestly; persistence is tested only when promised.

## Release gates and ownership

Name the person responsible for the candidate and release decision in its plan. Before declaring a release ready:

1. Relevant automated checks pass on the exact candidate; native builds pass for each claimed platform.
2. Every mandatory acceptance case passes on each claimed environment. Required cases marked `NOT_TESTED` block that claim.
3. No unresolved critical or high-impact issue remains in launch, editing, promised data retention, focus, quit or relevant desktop recovery. Record lower-impact issues and their disposition.
4. User-testing findings and accessibility results are reviewed. Any scope reduction or skipped user testing has an explicit rationale and limits on the release claim.
5. The tested distribution artifact and results are linked, and the release owner records the decision. Passing CI alone never makes the release decision.

Internal checkpoints may remain incomplete. Label them as checkpoints and list the outstanding gates. Never convert missing evidence into a completed release.

Current release: [0.1.0 plan](releases/0.1.0/PLAN.md), [user testing](releases/0.1.0/USER_TESTING.md), [results](releases/0.1.0/RESULTS.md).
