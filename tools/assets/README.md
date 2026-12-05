# Asset tools

`validate.py` checks existing regional and production manifests. The
`departure/` helpers export and inspect the editable composition blockout.

## Local upscale and bounded export

From the repository root, with the existing Pillow dependency:

```sh
python3 tools/assets/upscale.py path/to/original.png path/to/new-revision --width 2560 --height 1440
```

This is deterministic Lanczos resampling, with **zero generation/API calls**.
It does not invent new detail. The source must be RGB/RGBA PNG and the output
directory must not exist. Originals and earlier revisions are never replaced.

The tool enlarges the complete plane once, filters premultiplied alpha to
prevent hidden transparent colours bleeding into edges, and centre-crops
without stretching the composition. Odd excess pixels are removed from the
right/bottom. Source/output sizes, hashes, Pillow/tool version, scale and crop
are recorded in `export.json`; ICC profiles are retained when supplied.

`upscaled.png` is the full review plane. The numbered RGBA8 tiles fit the
current 2304×1536 texture limit, including one neighbour texel at internal
edges. `content_rect` records placement in the exported plane; `source_box`
and `uv` exclude guards from the placed rectangle. All guards derive from
the same enlarged plane. Preserve the original scene origin, rail anchor and
world coverage when registering these exports; enlargement does not add
landscape length. This export recipe does not load itself into the game.

Review the complete output and tile joins at the intended size, then in the
native scene. Enlarged files remain draft assets. Mathematical reconstruction
and hash tests prove export integrity, not artistic quality.

```sh
python3 -m unittest discover -s tools/assets/tests -v
```
