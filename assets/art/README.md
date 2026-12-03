# Active prototype artwork

Four active PNG layers, generated/revised with built-in imagegen. Current direction: painterly fresh countryside, bold graphic petrol-blue/ivory modern steam, restrained copper trim. The older pixel-art variants remain provenance only.

| Asset | Role |
| --- | --- |
| `hills-painted.png` | Transparent painted river valley and sparse settlement |
| `ground-painted.png` | Outside-only railway and painted grass bank |
| `train-painted.png` | Graphic right-facing modern-steam consist |
| `window.png` | Older white/blue interior, genuine transparent opening; repaint pending |

The user’s references inform composition and visual hierarchy. No third-party game assets, UI, logos or characters are bundled. Sky/clouds are code-generated; `archive/painted-sky.png` is not embedded. Assets remain drafts awaiting owner approval.

PNGs are embedded and decoded once. GPU textures are reused; horizontal UV mirroring replaces separate image copies, and mirrored normals flip X; three scenery layers pass continuously at different speeds. The train and window preserve proportions. Window excludes the near track/verge entirely; Outside displays the full bank through the lower edge. Runtime alpha-derived anchors align the exterior train with its rails.

Active assets and their named source variants belong here; historical native captures live in versioned test evidence. See [exact generation and edit prompts](PROMPTS.md), [art direction](../../docs/art/DIRECTION.md), and the sibling font directory for its license. Art approval remains pending.

The material renderer lights these PNGs without rewriting their pixels. Explicit UV surface directions, window/lamp masks and a procedural sky live in `src/ui/material/shaders/`. Existing baked highlights/shadows remain a limitation; broad terrain normal fields are approximations. Clouds are procedural. Prefer purpose-authored albedo/normal/emission layers for the future asset revision.

## Painterly pass (3 December 2026)

Active landscape/train inputs are now `hills-painted.png`, `ground-painted.png`, `train-painted.png`, plus the older `window.png`. Original `hills.png`, `ground.png`, `train.png` remain reference/provenance, not additional uploaded textures. The painted variants were edited with built-in imagegen, then inspected as layers and in the native app. Exact prompts are recorded in [PAINTERLY_PROMPTS.md](PAINTERLY_PROMPTS.md). They are generated draft assets, not handmade or owner-approved. Linear sampling and continuous cloud light replace the previous pixel presentation. Interior repaint is still outstanding.
