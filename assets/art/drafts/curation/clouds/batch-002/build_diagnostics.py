#!/usr/bin/env python3
"""Read-only source inspection and labelled comparison composites; never edit assets."""
from pathlib import Path
import hashlib, json, sys
from PIL import Image, ImageDraw, ImageFont
ROOT = Path(__file__).resolve().parent
REPO = ROOT.parents[5]
sys.path.insert(0, str(REPO / "tools/loops"))
from art_packet import composite
F = str(REPO / "assets/fonts/NotoSans-Regular.ttf")
font = ImageFont.truetype(F, 17)
small = ImageFont.truetype(F, 13)
big = ImageFont.truetype(F, 26)
batch = json.loads((ROOT/"batch.json").read_text())
by_id = {p["id"]:p for p in batch["candidates"]}
images = {}
measurements = []
for p in batch["candidates"]:
    path = ROOT/p["file"]
    im = Image.open(path).convert("RGBA")
    images[p["id"]] = im
    a = im.getchannel("A")
    w,h = im.size
    box = a.point(lambda v:255 if v>16 else 0).getbbox()
    edges = [a.crop((0,0,w,1)), a.crop((0,h-1,w,h)), a.crop((0,0,1,h)), a.crop((w-1,0,w,h))]
    m = {"id":p["id"],"file":p["file"],"dimensions":list(im.size),"mode":im.mode,
         "sha256":hashlib.sha256(path.read_bytes()).hexdigest(),
         "source_copy_identical":path.read_bytes()==Path(p["original_tool_path"]).read_bytes(),
         "alpha_range":a.getextrema(),"edge_alpha_max":max(e.getextrema()[1] for e in edges),
         "alpha_gt_16_bbox":box,"alpha_gt_16_margins":[box[0],box[1],w-box[2],h-box[3]],
         "native_motion":"NOT_TESTED"}
    measurements.append(m)
    p.update({k:m[k] for k in ["sha256","dimensions","mode","alpha_range","source_copy_identical"]})
refs = [
 ("Reservoir Branch · official reference", REPO/"assets/art/drafts/daytime-routes/reservoir-mid-detail.png"),
 ("Downland · cloud reference", REPO/"assets/art/drafts/daytime-routes/downland.png")]
reference_records=[{"file":str(path.relative_to(REPO)),"sha256":hashlib.sha256(path.read_bytes()).hexdigest()} for _,path in refs]
reference_records.append({"file":"assets/art/train-mechanical.png","sha256":hashlib.sha256((REPO/"assets/art/train-mechanical.png").read_bytes()).hexdigest()})
(ROOT/"technical-review.json").write_text(json.dumps({"candidates":measurements,"references":reference_records,
    "limits":"Source alpha/dimensions and static diagnostics only; native motion, cloud selection, relighting, crops and performance NOT_TESTED."},indent=2)+"\n")
(ROOT/"batch.json").write_text(json.dumps(batch,indent=2)+"\n")
sky="#6396cb"
order=["03-fair-tower","02-fair-broken","04-broken-cloud","05-overcast-v2","08-rain-front","10-snow-bank","11-low-mist","06-fearsome-shelf","09-colossal-anvil","12-luminous-cathedral"]
cards=[(title,Image.open(path).convert("RGB"),"Full reference painting, reduced") for title,path in refs]
for id in order:
    p=by_id[id]
    cards.append((id.split("-")[0]+" · "+p["title"],composite(images[id],sky),
                  ("RARE / EXCEPTIONAL" if p["rarity"]=="rare-exceptional" else p["weather"])))
sheet=Image.new("RGB",(1568,1700),"#eae5d9")
d=ImageDraw.Draw(sheet)
d.text((16,14),"Weather cloud candidates · reference comparison",font=big,fill="#202a31")
d.text((16,49),"4 December 2026 | Actual alpha on one shared blue sky | Static comparisons, not native game captures",font=font,fill="#43505c")
for i,(title,im,subtitle) in enumerate(cards):
    x=16+(i%3)*520; y=88+(i//3)*398
    im.thumbnail((504,336),Image.Resampling.LANCZOS)
    sheet.paste(im,(x+(504-im.width)//2,y+(336-im.height)//2))
    d.text((x,y+344),title,font=font,fill="#202a31")
    d.text((x,y+370),subtitle,font=small,fill="#43505c")
sheet.save(ROOT/"reference-comparison.png")
# Original RGBA on three contrasting fields, kept in 6-row sheets for readable export.
for group,n in [(batch["candidates"][:6],1),(batch["candidates"][6:],2)]:
    alpha=Image.new("RGB",(1184,90+280*len(group)),"#eae5d9")
    d=ImageDraw.Draw(alpha)
    d.text((16,12),f"Alpha inspection {n} · blue / dark / pale",font=big,fill="#202a31")
    d.text((16,49),"Diagnostic composites only; candidate source pixels are untouched.",font=font,fill="#43505c")
    for row,p in enumerate(group):
        y=85+row*280
        for col,bg in enumerate([sky,"#182331","#eee8dc"]):
            im=composite(images[p["id"]],bg).resize((384,256),Image.Resampling.LANCZOS)
            alpha.paste(im,(8+col*392,y))
        d.text((8,y+258),p["id"],font=small,fill="#202a31")
    alpha.save(ROOT/f"alpha-review-{n}.png")
# Native-size sky-only studies: fixed 2 source pixels per logical pixel; no simulation.
scale_dir=ROOT/"scale-studies";scale_dir.mkdir(exist_ok=True)
for id in order:
    out=Image.new("RGBA",(1120,720),sky)
    im=images[id].resize((768,512),Image.Resampling.LANCZOS)
    out.alpha_composite(im,(176,80))
    d=ImageDraw.Draw(out)
    d.text((20,16),id+" · 1120 × 720 static sky study",font=big,fill="#172b42")
    d.text((20,665),"Cloud shown at 2 source px per logical px. No native scene, motion or weather lighting.",font=font,fill="#172b42")
    out.convert("RGB").save(scale_dir/(id+".png"))
# Compact rare-weather selection for delivery, backgrounds do not tint the source.
rare=Image.new("RGB",(1536,450),"#eae5d9")
d=ImageDraw.Draw(rare)
d.text((14,12),"Rare skies · fearsome / awe inspiring",font=big,fill="#202a31")
for col,id in enumerate(["06-fearsome-shelf","09-colossal-anvil","12-luminous-cathedral"]):
    im=composite(images[id],sky).resize((496,331),Image.Resampling.LANCZOS)
    rare.paste(im,(8+col*512,56))
    d.text((8+col*512,396),id.split("-")[0]+" · "+by_id[id]["title"],font=font,fill="#202a31")
rare.save(ROOT/"rare-skies.png")
# Initial negative feedback remains visible and traceable.
initial=Image.new("RGB",(1024,410),"#eae5d9")
d=ImageDraw.Draw(initial)
for col,id in enumerate(["01-high-streaks","05-overcast-sheet"]):
    im=composite(images[id],sky).resize((496,331),Image.Resampling.LANCZOS)
    initial.paste(im,(8+col*512,8))
    d.text((8+col*512,348),id,font=font,fill="#202a31")
    d.text((8+col*512,378),"Initial direction: owner said a bit jank",font=small,fill="#43505c")
initial.save(ROOT/"initial-feedback.png")
# Actual submitted prompts only. Initial plan contains unsubmitted entries and is not a call ledger.
lines=["# Exact submitted prompts and provenance","",
"Built-in image_gen.imagegen; model/seed are not exposed. Twelve calls: four new generations and eight reference-guided variations. No CLI fallback. Original outputs are copied byte-for-byte; diagnostics only composite/resize copies.","",
"The two official landscape references and the official train were visually inspected. Initial calls used their written visual analysis without image-input arguments. All eight later variations use the first displayed cloud, 03-fair-tower.png, as the edit/style target after the owner's positive feedback.","",
"prompts.json is the original plan, including entries never submitted. This file and batch.json record only completed calls. The first four submitted calls appear in display order in initial-generation-record.json.",""]
for p in batch["candidates"]:
    lines += ["## "+p["id"],"",f"File: [{p['file']}]({p['file']})",
              "Original tool output: "+p["original_tool_path"],"SHA-256: "+p["sha256"],
              "transparent_background: true",
              "referenced_image_paths: "+json.dumps(p.get("referenced_image_paths","omitted (new generation)")),
              "","Exact prompt:","","```text",p["prompt"],"```",""]
(ROOT/"PROMPTS.md").write_text("\n".join(lines))
print(json.dumps({"source_count":len(images),"comparison_count":len(order),"all_source_copies_identical":all(m["source_copy_identical"] for m in measurements),"reference_count":len(reference_records)},indent=2))
