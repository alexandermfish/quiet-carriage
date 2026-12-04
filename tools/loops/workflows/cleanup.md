# Rejected draft cleanup loop

Cleanup follows explicit owner decisions. Default to a plan:

```sh
python3 tools/loops/cleanup.py assets/art/drafts/curation/CITY/BATCH/batch.json
```

The helper considers only hash-matching rejected PNGs declared in a curation batch. It protects kept/pending/revised files, symlinks, files outside the curation tree and references from source or other packets. It preserves prompts, manifests, decision notes, hashes and cleanup history.

Inspect the plan. When the user has authorized removing rejected drafts, run the same command with `--apply` through the normal execution-permission mechanism. Recheck references and hashes at deletion time. Do not remove existing art merely because it looks unused, and do not turn low automated scores or a missing selection into owner rejection.

After cleanup, verify retained candidates still exist and the batch remains understandable. Record deleted paths/bytes and protected files with reasons. If active source/manifests changed, run their relevant checks. The loop ends when the explicit rejection list is processed; it is not an unbounded filesystem sweeper.
