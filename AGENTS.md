# Standing art and engineering direction

The owner's directive for **every art decision** is “make it look less AI-generated.” Use deliberate composition, coherent geometry, clear material hierarchy and restraint. Inspect at native in-app scale; generated artwork is a draft, not owner-approved or handmade art. Preserve honest provenance and exact prompts.

The latest direction supersedes the earlier fine-pixel-art target: **painterly backgrounds, a bold semi-minimal train informed by Hades, and tactile literary UI informed by Disco Elysium / Hades**. These references supply principles, not assets, logos or copied layouts. No pixel filter, random grain, excessive microdetail, generic ornament, malformed windows or muddy grading. Keep bright happy daytime; twilight has its own light and palette. Train starts as refined modern steam with rectangular coaches; electric/maglev remain brainstorms.

Keep Rust-native presentation and domain logic. No JS/TS/web frontend or local web server. No task persistence until requested. Keep clocks, decorative motion and network operations independent. Debug defaults on for now, with a single disable flag.

Development boundaries and independently assignable work packages are in [docs/PARALLEL_DEVELOPMENT.md](docs/PARALLEL_DEVELOPMENT.md). Coordinate shared contracts before editing them. Do not infer authorization to spawn agents merely from a request to make the architecture parallelizable.
