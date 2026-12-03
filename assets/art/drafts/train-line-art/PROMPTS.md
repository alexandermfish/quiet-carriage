# Train line-art generation prompts

Generated using Codex’s built-in image tool with transparency enabled for all four calls. The first two outputs established the geometry. The last two calls redrew those outputs in the muted livery.

| Call | Inputs | Saved result |
| --- | --- | --- |
| Sleek geometry draft | Close line-art reference, wide line-art reference, former prototype sprite `train-painted.png` | Intermediate |
| Mechanical geometry draft | Sleek geometry draft | Intermediate |
| Sleek palette and line pass | Sleek geometry draft, close line-art reference | Retired sleek sprite `train-sleek.png` |
| Mechanical palette and line pass | Mechanical geometry draft, close line-art reference | [Official mechanical sprite](../../train-mechanical.png) |

## Sleek geometry draft

```text
Create one original transparent 2D game sprite draft for A Quiet Carriage. Draw a right-facing modernised steam locomotive, the sleek candidate, coupled to exactly one long rectangular passenger coach on the left.

Reference image 1 is for line hierarchy at close range, reference image 2 is for readability at a distance, and reference image 3 is for the existing rail contact and long side-on framing. Draw original train artwork. Use a strict orthographic side elevation, without perspective, showing the complete consist with generous transparent margins on all sides. Use a wide landscape canvas and keep the train centred vertically and horizontally.

The locomotive has a partly streamlined petrol-blue boiler and a clean tapered front with a separate short chimney read clearly above the boiler. Give the cab a visible window and the boiler an identifiable cylindrical volume. A single understated warm-ivory stripe and small copper fittings accent the blue. Make the one long warm-ivory rectangular coach a simple repeatable design: dark petrol-blue roof, flat sides, five evenly spaced rectangular passenger windows, one narrow door near each end, a slender petrol-blue belt line, and two small two-axle bogies.

Use exactly three fully visible equal-diameter spoked driving wheels. Draw the three wheels as circles from the side with equally spaced centres, clearly visible small centred hubs and level axle centres. All wheels, including coach bogies and any smaller engine wheels, touch the same horizontal baseline. Leave a clean uninterrupted strip across the three driving wheels for a separately animated coupling rod, without painting a connecting rod, crank arm, or extra pin on the sprite. No overlaps or shadows hide the three driver rims.

Use a strong ink outer contour, finer structural lines and broad, quiet colour fills. Reserve details for doors, windows, boiler seams, and running gear. Use neutral diffuse daylight and restrained material shading, with broad controlled planes instead of glossy highlights. The output is only the locomotive and its one coach on a genuinely transparent background, with no track, scenery, steam plume, lettering or cast shadow.
```

## Mechanical geometry draft

```text
Edit the attached sleek draft to create the visibly mechanical candidate for the same original A Quiet Carriage train. Return a complete transparent sprite of one right-facing modernised steam locomotive and the same one long rectangular passenger coach.

Keep the coach on the left as close to the input as possible, ideally pixel-for-pixel. Preserve its profile, dimensions, five windows, door positions, dark blue roof and belt line, ivory colour, bogies and coupling position. Keep the canvas framing, strict orthographic side elevation, scale, rail contact baseline, locomotive wheel spacing, and generous transparent margins. Preserve the clean ink contour, fine construction lines, broad colour fills, petrol-blue and warm-ivory colour scheme, light copper accents, neutral soft daylight and understated shadows.

Redraw the locomotive at the right only. Replace the fully faired nose with a short, partly streamlined front around a clearly cylindrical boiler with a distinct round smokebox profile read from the side. Show a slightly taller separate chimney, a small steam dome, a compact cab, clear lower-frame geometry, and a slim external pipe or handrail above the running gear. Keep it a refined working passenger engine with restrained detail. Use exactly three unobscured, circular, equal-diameter spoked driving wheels with equally spaced centres, small centred hubs, and a level axle line. Keep the bottom tangent of every wheel on the same baseline as the coach wheels. Leave the driving-wheel faces available for a separately animated coupling rod, without painting a connecting rod, crank arm, or extra pin.

Output only this complete coupled train, isolated on a genuinely transparent background, without track, scenery, smoke, lettering or cast shadow.
```

## Sleek palette and line pass

```text
Redraw reference image 1 as a hand-drawn 2D game sprite for A Quiet Carriage. Reference image 1 establishes the exact side-on geometry and framing of the sleek, partly faired steam locomotive on the right and its one rectangular passenger coach on the left. Reference image 2 is only an example of thin, selective line work and mostly flat colour. The result is an original train sprite.

Replace the livery with matte smoky slate-blue for the locomotive, warm stone grey for the coach sides, and matte charcoal for both roofs and the chassis. Use a quiet, thin slate stripe on the coach. Glass is flat dark grey-blue, barely tinted, with an occasional subdued pale vertical reflection. Copper appears only on one or two small, dull engine fittings. Paint the wheel hubs the same dark steel colour as the spokes. Use a limited set of matte pigments, with just one broad cel-shadow shape on any given panel. Remove scalloped and diagonal decorative highlights, shiny trim, bright gold hubs, turquoise glass and visible repeated seat silhouettes.

Use a clean fine graphite-blue contour and thinner structure lines. Give just enough variation in line weight to distinguish underside, front edge of a door and panel seam. Keep manufactured geometry precise, letter-free, and freely drawn in the character of a restrained editorial rail illustration. Flat matte fills and an unbroken silhouette should read from a distance. No sticker outline, bevels, gradients, speckle, ornamental piping, or heavy black borders around each window.

Keep the input's full train profile, side elevation, coach design, coupling position, and transparent margins. Preserve exactly three round, matching, equal-spaced driving wheels with clearly centred hubs, level axles and a common rail baseline with the coach wheels. Leave the three driver faces clear for the actual game to render a moving rod. The output is a single complete train sprite on a truly transparent background. No scenery, rail, steam, text, or cast shadow.
```

## Mechanical palette and line pass

```text
Redraw reference image 1 as a hand-drawn 2D game sprite for A Quiet Carriage. Reference image 1 establishes the exact side-on geometry and framing of the more mechanical, exposed-boiler steam locomotive on the right and its one rectangular passenger coach on the left. Reference image 2 is only an example of thin, selective line work and mostly flat colour. The result is an original train sprite.

Replace the livery with matte smoky slate-blue for the locomotive, warm stone grey for the coach sides, and matte charcoal for both roofs and the chassis. Use a quiet, thin slate stripe on the coach. Glass is flat dark grey-blue, barely tinted, with an occasional subdued pale vertical reflection. Copper appears only on one or two small, dull engine fittings. Paint the wheel hubs the same dark steel colour as the spokes. Use a limited set of matte pigments, with just one broad cel-shadow shape on any given panel. Remove scalloped and diagonal decorative highlights, shiny trim, bright gold hubs, turquoise glass and visible repeated seat silhouettes.

Use a clean fine graphite-blue contour and thinner structure lines. Give just enough variation in line weight to distinguish underside, front edge of a door and panel seam. Keep manufactured geometry precise, letter-free, and freely drawn in the character of a restrained editorial rail illustration. Flat matte fills and an unbroken silhouette should read from a distance. No sticker outline, bevels, gradients, speckle, ornamental piping, or heavy black borders around each window.

Keep the input's full train profile, side elevation, coach design, coupling position, and transparent margins. Preserve exactly three round, matching, equal-spaced driving wheels with clearly centred hubs, level axles and a common rail baseline with the coach wheels. Leave the three driver faces clear for the actual game to render a moving rod. The output is a single complete train sprite on a truly transparent background. No scenery, rail, steam, text, or cast shadow.
```
