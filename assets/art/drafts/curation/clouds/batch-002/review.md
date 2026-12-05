# Weather cloud candidates · 4 December 2026

Twelve original generated studies are saved here. The [current comparison](reference-comparison.png) presents ten directions beside the Reservoir Branch and Downland references; the two weaker initial directions remain in [initial feedback](initial-feedback.png). All source PNGs are unchanged copies of the built-in image generator's outputs. [Exact submitted prompts](PROMPTS.md) · [Candidate records](batch.json) · [Technical inspection](technical-review.json).

## Owner direction and response

The first displayed image was **03-fair-tower**, followed by **01-high-streaks** and **05-overcast-sheet**. The owner said “1st is good others look a bit jank”. The first bank became the direct image reference for eight subsequent variations. The initial streaks/sheet remain traceable but are excluded from the current comparison. The fourth initial output, 08, arrived after that feedback; it has no owner verdict.

The further direction was that clouds should occasionally be “utterly fearsome, inspiring, awe inspiring”. Candidates 06, 09 and 12 explore that exceptional end of the range. This is an art-intensity designation, not an implemented occurrence rate. No other candidate has been owner-approved.

## Reference comparison

Reservoir contributes the large asymmetric sunlit bank, sweeping ivory/blue planes and quieter trailing forms. Downland contributes a tall off-centre crest and ample surrounding sky. The new massed candidates retain that light/shadow structure, but their brush surface is softer and more finely textured than the references' flatter, more decisive painted marks. The references also gain scale from terrain and open sky; an isolated bank cannot establish the finished scene's sense of awe. The official slate train was inspected for material hierarchy: cloud edges should remain softer than its engineering lines.

| ID / file | Weather role | Assessment against references and latest direction |
| --- | --- | --- |
| [02 · Small fair-weather cumulus](02-fair-broken.png) | Fair / scattered | Unequal main mass and small companion leave useful open space. Calmer alternative to 03. The main body is still rather substantial for sparse coverage. |
| [03 · Tall fair-weather bank](03-fair-tower.png) | Fair / partly cloudy | Owner's positive benchmark. Broad cream and blue planes, asymmetric rise and long skirt are closest to the original requested direction. |
| [04 · Broken cloud cover](04-broken-cloud.png) | Mostly cloudy | Coherent unequal masses and a readable gap. Still fairly sunlit/cumulus-like; it does not establish a complete broken ceiling on its own. |
| [05 v2 · Overcast with depth](05-overcast-v2.png) | Overcast / drizzle | More volume and a better underside than the first sheet. Remains a finite bank, not a finished full-sky overcast composition. |
| [08 · Gathering rain front](08-rain-front.png) | Rain / approaching front | Broad darker belly carries weather clearly while keeping the reference's offset shoulder. Intermediate intensity between ordinary and severe skies. |
| [10 · Winter snow bank](10-snow-bank.png) | Snow / cold overcast | Cold pearl palette, soft diffuse light and a quiet underside. Shape still resembles cumulus: snow conditions need the separate precipitation/light treatment to read. |
| [11 · Low mist bank](11-low-mist.png) | Mist / low stratus | Lower and softer than the other banks, but still too much like an isolated wispy cloud to establish convincing ground fog. Weakest current direction; revise before production. |
| [06 · Fearsome advancing shelf](06-fearsome-shelf.png) | Rare severe storm | Strongest dark weight: a vast blue-black vaulted underside beneath a lit shoulder. Reads as a threatening advancing front. More curling/wave-like than a flat shelf; judge it low over terrain. |
| [09 · Colossal thunderhead](09-colossal-anvil.png) | Rare severe thunderstorm | Strongest fear/awe candidate. Deep base, enormous rise and bright spreading crown remain legible at 1120 × 720. The upper shape is swept and wing-like rather than a strict flat anvil. |
| [12 · Sunlit cloud cathedral](12-luminous-cathedral.png) | Rare luminous clearing | Strongest inspiring candidate. The towering ivory face and deep blue interior extend 03's light/volume without adding noise or orange grading. Needs a low landscape and room around the crest to communicate scale. |

These weather labels are authored visual interpretations, not diagnoses from weather observations. Clear weather can use empty sky. Rain, drizzle and snow particles are intentionally separate from cloud paint.

## Inspection and limits

- All 12 files decode as **1536 × 1024 RGBA**, with alpha range **0–254**, and their copied hashes match their original tool outputs. Every outermost-edge alpha is at most **1/255**.
- Inspected each generated output, the reference comparison, both alpha sheets, and 03/09/12 at the labelled 1120 × 720 study size. Actual composites on blue, dark and pale fields do **not** show the broad glow seen in the raw tool previews; no prominent rectangular matte was visible. See [alpha sheet 1](alpha-review-1.png) and [alpha sheet 2](alpha-review-2.png).
- Requested 100px margins were not consistently delivered. At alpha above 16/255, 06 has only 10px on the left; 09 and 12 have 15px. The exceptional banks need generous production padding and crop tests. The source images were not trimmed, recoloured, mirrored, repaired or promoted.
- The [scale studies](scale-studies) show a 768 × 512 cloud canvas on a 1120 × 720 flat sky, at two source pixels per logical pixel. They are static diagnostics, **not native captures** or assembled landscape reviews.
- **Native scene and motion: NOT_TESTED.** The current native cloud path still calls the procedural `cloud_material`; the manifest binding supports terrain roles and cannot preview these cloud PNGs. No native cloud selector or rendering change was made for this candidate request. Therefore train/terrain light agreement, moving crop boundaries, wind/pause behavior, weather transitions, repeated silhouettes, long travel and GPU cost remain unverified. The native full-scene check must follow cloud-preview integration.
- Original plans in `prompts.json` include unsubmitted ideas. `PROMPTS.md` and `batch.json` are the authoritative completed-call record: four initial generations plus eight image-guided variations, **12 calls total**. Built-in tool only; no CLI fallback. `build_diagnostics.py` reproduces measurements and review composites without modifying source PNGs.

Suggested art shortlist: retain **03** as the fair-weather benchmark; compare **06 / 09 / 12** for rare fearsome or inspiring skies. Improve full-ceiling overcast and low fog before treating those families as production-ready.
