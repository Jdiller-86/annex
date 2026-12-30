"""Inspect output of Annex --verify-households, --verify-people and --verify-actions.

Usage: python scripts/check_households.py --ui DIR [--ui DIR...] --people DIR --actions DIR
Add --require-review --review FILE for the signed-off candidate check. A
machine check alone does not assess beauty, intent, or human completion time.
"""
import argparse
from hashlib import sha256
from itertools import combinations
import json
from math import isfinite
from pathlib import Path
import struct
import zlib


SCENES = """
00-title 00-settings 00-homes 01-city 02-paused 03-directory 03-search 03-doors 03-no-homes 03a-create 03b-ties 03c-roles 03d-resident 04-live 04a-queue 04i-find 04j-shower 04k-jobs 04l-unmatched 04m-search-friend
04n-help 04o-camera 04p-meals 04q-plan 04r-talk 04s-jobs 04t-style 04u-furniture 04v-building 04w-mode 04x-food
04b-close 04c-full 04d-social 04e-together 04f-personal 04g-contact 04h-not-ready 05-upstairs 06-identity 07-face 07a-eyes 07b-lips 07c-makeup 07d-profile 07e-diamond 07f-shape
08-hair 08a-frames 08b-beard 09-clothes 09a-bottoms 09b-shoes 09c-hats
09d-accessories 09e-prints 09f-dyed 09g-weave 09h-turned 10-traits 11-family 12-buy 12a-beds 12b-pins 12c-customize 12d-pattern 12e-metal 12f-turned 12g-customized 13-place 13a-storage 13b-in-place
14-build 15-levels 15a-stair-preview 15b-connected 16-finishes 17-exterior 17a-roof 17d-tiles 17b-siding 17c-committed 17e-window 17f-gable 18-renovated 18a-couch 19-activities
20-outings 20a-route 21-people 22-goals 22a-ambition 22b-skills
22d-cooking-journal 22c-rewards 23-work 23a-approach 23b-projects
23c-commitment 24-budget 25-journal 26-home 26a-rooms 27-orders
28-cooking 29-pause 29a-settings 29b-load 29c-save 29d-follow-cook 30-city 30b-resume-cook 30a-quit 31-reload 32-restored 32a-find 33-other-homes
34-visit 34a-journey 35-visitor 36-guest-actions 36a-chat 36b-support
37-visit-restored 38-mood 39-parent 40-created 41-continue 42-saves 43-arriving 44-arrived
""".split()
COMMON = {"Find", "Activities", "Build", "Buy", "Edit people", "Work", "People",
          "Outings", "Hunger", "Hygiene", "Energy", "Social", "Fun", "Health",
          "Bladder", "Goals", "Journal", "Homes", "Autonomy", "Menu", "Follow",
          "Close-up", "Exterior", "Cutaway", "Perspective", "Fit home"}
TASKS = set("""
new_household pick_resident resume_home find_household address_search pick_door find_person start_creator play_home play pause select_resident eat talk talk_in_person choose_conversation control_in_room
help_menu help_key help_camera help_food
open_find keyboard_find find_contact ask_shower find_shower find_job find_couch
do_next cancel_next cancel_current follow close_up fit_home open_studio portrait_hair
portrait_face portrait_clothes portrait_trousers portrait_shoes portrait_eyes portrait_lips portrait_jaw undo_look redo_look face_study adjust_brows open_buy
find_beds pin_product open_customization pattern_sofa turn_product use_design store_sofa restyle_in_place switch_build add_floor connect_floor view_exterior try_roof place_window inspect_interior commit_family choose_hair choose_frames
choose_top choose_trousers choose_shoes choose_hat choose_accessory wear_outfit
choose_parent add_child print_top print_bottom turn_resident forward
""".split())
# Seconds to complete a real, unaided task after reading the prompt.
TIMES = dict(resident=15, meal=20, conversation=30, cancel=15,
             edit=60, sofa=60, door=90, return_to_city=30)
RATINGS = {"anatomy", "faces", "motion", "clothing", "navigation", "legibility"}
EXPRESSIONS = "Neutral Happy Sad Angry Afraid Embarrassed Flirty Focused Bored Tired Disgusted Surprised".split()
EXPRESSION_MINIMUM = 10
ACTIVITIES = ("cook", "talk", "eat", "sleep", "read", "snack", "drink", "call", "guitar", "violin", "paint", "draw",
              "carpentry", "sew", "repair", "gift", "hug", "propose")
STAGES = {"Toddler", "Child", "Teen", "Adult", "Elder"}
# Use named options rather than counts. A hat can hide an entire hairline,
# so every accessory should be seen on more than a palette icon.
LOOKS = {
    "hair": "Crop Wave Part Coils Bob Curl Bun Pony Braid Long Pixie Fringe Locks Fade Bald Twin",
    "beard": "None Stubble Mustache Goatee Beard",
    "glasses": "None Round Square Sun",
}
OUTFITS = {
    "hat": "None Beanie Cap Sun Band",
    "top": "Tee Button Knit Hoodie Polo Blazer Coat Overalls Sweater Stripe Dress",
    "bottom": "Jeans Pants Cuff Shorts Skirt Long Jog",
    "shoes": "Sneaker Boot Oxford Slip Trainer Socks",
}
SHELL = {"01-city", "02-paused", "30-city"}


def require(test, reason):
    if not test:
        raise ValueError(reason)


def png(path, size):
    data = path.read_bytes()
    require(data.startswith(b"\x89PNG\r\n\x1a\n"), f"{path}: not a PNG")
    require(struct.unpack(">II", data[16:24]) == size, f"{path}: wrong dimensions")
    start, has_pixels = 8, False
    while start < len(data):
        n, chunk = struct.unpack_from(">I4s", data, start)
        end = start + 8 + n
        require(zlib.crc32(data[start + 4:end]) == struct.unpack_from(">I", data, end)[0],
                f"{path}: invalid {chunk} checksum")
        has_pixels |= chunk == b"IDAT" and n > 0
        start = end + 4
    require(has_pixels and chunk == b"IEND", f"{path}: incomplete PNG")
    return sha256(data).hexdigest()


def overlap(a, b):
    x, y, w, h = a
    i, j, u, v = b
    return min(x + w, i + u) - max(x, i), min(y + h, j + v) - max(y, j)


def geometry(scene):
    name = scene["scene"]
    hits, texts = (scene["ui"][k] for k in ("controls", "text"))
    scale = scene["points_per_pixel"]
    width, height = (px * scale for px in scene["window"])
    require(isfinite(scale) and scale > 0, f"{name}: invalid UI scale")
    require(hits and texts, f"{name}: no control evidence")
    require(len({c["id"] for c in hits}) == len(hits), f"{name}: repeated control ID")
    for c in hits:
        x, y, w, h = c["rect"]
        label = c["labels"] or c["hint"]
        require(label, f"{name}: unnamed control at {x}, {y}")
        require(all(map(isfinite, c["rect"])) and min(x, y) >= -0.5 and
                x + w <= width + .5 and y + h <= height + .5, f"{name}: offscreen {label}")
        minimum = 32 if name == "04-live" and COMMON.intersection(c["labels"]) else 24
        require(min(w, h) >= minimum - .2, f"{name}: undersized {label} at {w} by {h}")
    for t in texts:
        label = t["text"]
        require(t["size"] >= 12.5, f"{name}: small type {label!r}")
        require(not t["elided"], f"{name}: ellipsis in {label!r}")
        require(all(t["rect"][k] - t["clip"][k] <= 1 for k in (2, 3)),
                f"{name}: cut off {label!r}")
    for a, b in combinations(hits, 2):
        require(min(overlap(a["rect"], b["rect"])) <= .6,
                f"{name}: overlapping buttons {a['labels']} and {b['labels']}")
    for a, b in combinations(texts, 2):
        x, y = overlap(a["clip"], b["clip"])
        if x > 3 and y > .35 * min(a["rect"][3], b["rect"][3]):
            raise ValueError(f"{name}: overlapping text {a['text']!r} and {b['text']!r}")
    return len(hits)


def tasks(report):
    steps = report["tasks"]
    found = {entry["id"] for entry in steps}
    require(len(found) == len(steps) and TASKS <= found, f"Missing or duplicate tasks {TASKS - found}")
    for item in steps:
        limit = 2 if item["id"] in {"help_menu", "help_camera", "help_food", "find_contact", "find_job", "find_couch", "find_household", "address_search", "pick_door", "find_person",
                                     "talk_in_person", "choose_conversation", "control_in_room",
                                     "find_beds", "choose_frames", "choose_top",
                                     "choose_trousers", "choose_shoes", "choose_hat", "choose_accessory",
                                     "choose_parent", "print_top", "print_bottom", "pattern_sofa", "store_sofa"} else 1
        require(0 < item["interactions"] <= limit, f"Interaction budget exceeded for {item['id']}")
    require(report["interactions"] >= sum(i["interactions"] for i in steps), "Invalid input count")


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def digest(value):
    return sha256(json.dumps(value, sort_keys=True, allow_nan=False).encode()).hexdigest()


def mouth(scene, size):
    result = scene.get("mouth")
    require(isinstance(result, dict), "Missing mouth coverage")
    x, y, right, bottom = result["bounds"]
    require(0 < x < right < size[0] and 0 < y < bottom < size[1], "Mouth outside frame")
    area = (right - x) * (bottom - y)
    require(max(300, area * 0.6) < result["pixels"] <= area and result["holes"] == 0,
            "Background showing through lips or missing face")


def hover(scene):
    result = scene.get("hover")
    require(isinstance(result, dict), "Missing close-up hover comparison")
    pixels, changed, strong = (result[k] for k in ("pixels", "changed", "strong"))
    require(1000 < pixels <= scene["window"][0] * scene["window"][1] and
            0 <= strong <= changed <= pixels and changed > 10 and
            strong * 10 < pixels and 0 < result["mean"] < 5,
            "Hover must indicate selection while preserving the resident's colours")


def ui(folder):
    records = read(folder / "replay.json")
    actions = read(folder / "tasks.json")
    tasks(actions)
    scenes = {s["scene"]: s for s in records}
    missing = set(SCENES) - scenes.keys()
    require(not missing and len(scenes) == len(records), f"{folder}: missing or repeated scenes {missing}")
    size = tuple(records[0]["window"])
    images = {}
    count = 0
    for name, s in scenes.items():
        require(tuple(s["window"]) == size, f"{name}: window changed")
        images[name] = png(folder / f"{name}.png", size)
        if name not in SHELL:
            count += geometry(s)
        if s["mode"] == "household":
            forbidden = {"Roads", "Zones", "Info views", "Problems", "Advisor", "Map"}
        else:
            forbidden = {"Buy", "Edit people", "Activities", "Outings", "Autonomy"}
        require(not forbidden.intersection(s["labels"]), f"{name}: tools from the other mode")
    hover(scenes["29d-follow-cook"])
    mouth(scenes["04b-close"], size)
    arrival, ready = scenes["43-arriving"], scenes["44-arrived"]
    require(arrival["arriving"] and not ready["arriving"] and
            arrival["minute"] == ready["minute"] and arrival["members"] == ready["members"] and
            ready["portraits"] == ready["members"] and ready["missing"] == 0 and
            not (COMMON & set(arrival["labels"])) and COMMON <= set(ready["labels"]),
            "Incomplete household exposed during first visit")
    live = scenes["04-live"]
    pane = live.get("window_depth", {})
    require(40 <= pane.get("through", 0) <= 100 and 1 <= pane.get("rail", 0) <= 10,
            "No view through a framed window")
    require(COMMON.issubset(live["labels"]), "Missing a common control in live play")
    require("Roads" in scenes["30-city"]["labels"], "Did not return to city management")
    require(scenes["18-renovated"]["items"] == live["items"] + 1 and
            scenes["18-renovated"]["cash"] < live["cash"], "Purchase or ledger missing")
    for key in ("cash", "items", "minute", "population", "members"):
        require(scenes["28-cooking"][key] == scenes["32-restored"][key], f"Reload changed {key}")
    require(scenes["40-created"]["members"] == 2, "Created household missing")
    print(f"{size[0]}x{size[1]}   {len(records)} scenes   {count} controls   "
          f"{len(actions['tasks'])} tasks   {actions['interactions']} inputs")
    return size, digest([records, actions, images])


def check_fittings(looks):
    def coverage(rows, types):
        for part, choices in types.items():
            missing = set(choices.split()) - {r[part] for r in rows}
            require(not missing, f"Missing {part} models: {sorted(missing)}")

    coverage(looks, LOOKS)
    require(all(x["wearing"] == "Casual" for x in looks), "Expected the everyday outfit")
    coverage([x["closet"][0] for x in looks], OUTFITS)


def paired_portraits(row, glasses):
    """Detect clipped, unlit, blank or wildly mismatched faces, including on dark skin.

    Luma percentiles are sampled from the actual pixels around the projected
    head joints. The reference room is the same, at noon, for every sitter.
    The check compares each eye to its own cheek, never to a skin swatch.
    """
    code = row["id"]
    for view, size, width in (("live", 720, 52), ("mirror", 1080, 116)):
        shot = row[view]
        span = shot["span"]
        require(shot["size"] == size and width <= span <= width * 2,
                f"{code}: wrong portrait scale in {view}")
        points = [shot[k]["eye"] for k in ("left", "right")] + [shot["lips"]]
        require(all(len(p) == 2 and all(span <= x <= size - span for x in p) for p in points)
                and points[0][0] + span * .9 <= points[1][0]
                and points[2][1] > max(p[1] for p in points[:2]) + span * .4,
                f"{code}: incomplete face in {view}")
        for side in ("left", "right"):
            for region in ("light", "cheek"):
                q = shot[side][region]
                require(len(q) == 4 and all(type(v) is int and 0 <= v <= 255 for v in q)
                        and q == sorted(q), f"{code}: invalid brightness sample")
            eye = shot[side]["light"]
            require(24 <= shot[side]["cheek"][1] <= 222, f"{code}: lost facial detail in {view}")
            if glasses == "Sun":
                require(eye[3] < 110 and eye[2] - eye[0] < 50, f"{code}: missing tinted lenses")
            else:
                require(eye[2] - eye[0] >= 70 and eye[3] >= 130,
                        f"{code}: lost {side} eye contrast in {view}")
    for side in ("left", "right"):
        a, b = row["live"][side], row["mirror"][side]
        cheek = a["cheek"][1] / b["cheek"][1]
        require(.66 <= cheek <= 1.40, f"{code}: check lighting between views")
        if glasses != "Sun":
            require(b["light"][1] > 0 and .63 <= a["light"][1] / b["light"][1] / cheek <= 1.50,
                    f"{code}: check {side} socket lighting between views")


def people(folder):
    if not (folder / "inspection.json").is_file():
        folder = folder / "people"
    records = read(folder / "inspection.json")
    images, models = {}, {}
    cast = {f"r{i:02}" for i in range(24)}
    angles = {"front", "three-quarter", "profile", "body"}
    emotions = {f"expression{i:02}": name for i, name in enumerate(EXPRESSIONS)}
    expected = {f"{name}-{angle}.png" for name in cast for angle in angles}
    expected.update(f"{name}-front.png" for name in emotions)
    for shot in records:
        view, model, file = shot["angle"], shot["case"], shot["file"]
        if view == "front":
            mouth(shot, (720, 720))
        code = model["id"]
        require(file == f"{code}-{view}.png" and file in expected and file not in images,
                f"Unexpected or repeated shot {file}")
        require(models.setdefault(code, model) == model, f"Resident changed between views of {code}")
        require(0 < shot["range"] < 1.5 if view != "body" else 2 < shot["range"] < 6,
                f"Incorrect lens in {file}")
        images[file] = png(folder / file, (720, 720))
    require(expected == images.keys(), f"Missing people frames {expected - images.keys()}")
    require({models[k]["stage"] for k in cast} == STAGES, "Missing life stages")
    require(len({tuple(models[k]["look"]["skin"]) for k in cast}) >= 12, "Missing skin tones")
    require(len({models[k]["resident"] % 6 for k in cast}) == 6, "Stances not varied")
    require(len({digest(models[k]["look"]) for k in cast}) == len(cast), "Duplicate profiles")
    check_fittings([models[k]["look"] for k in cast])
    pairs = read(folder / "pairs.json")
    require(len(pairs) == len(cast) and {p["id"] for p in pairs} == cast, "Incomplete studio cast")
    for pair in pairs:
        code = pair["id"]
        name = f"{code}-studio.png"
        require(pair["file"] == name, f"Wrong studio portrait for {code}")
        paired_portraits(pair, models[code]["look"]["glasses"])
        images[name] = png(folder / name, (1080, 1080))
    require(len({images[f"{k}-studio.png"] for k in cast}) == len(cast), "Repeated studio portrait")
    for k in cast:
        require(len({images[f"{k}-{a}.png"] for a in angles}) == len(angles),
                f"Repeated camera angle for {k}")
    subject = models["r08"]
    for name, emotion in emotions.items():
        m = models[name]
        require(m["expression"] == emotion and all(m[k] == subject[k] for k in
                ("age", "look", "resident", "seed")), f"Changed subject in {name}")
        file = f"{name}-transition.png"
        images[file] = png(folder / file, (720, 720))
    require(len({images[f"{k}-front.png"] for k in emotions}) == len(emotions), "Frozen face")
    scores = read(folder / "expressions.json")
    require({s["id"] for s in scores} == emotions.keys() and len(scores) == len(emotions),
            "Incomplete comparison of expression frames")
    for row in scores:
        require(row["nearest"] != row["id"] and row["nearest"] in emotions and
                row["compared_pixels"] == 48950 and
                0.01 < row["distinct_pixels"] / row["compared_pixels"] <= 1,
                f"Insufficient expression difference in {row['id']}")
        require(0 <= row["transition_strong"] <= row["compared_pixels"] * .01 and
                0 <= row["mean_error"] <= 3, f"Expression transition too slow in {row['id']}")
    print(f"{len(cast)} residents   {len(emotions)} expressions   "
          f"{len(images)} views   {max(s['mean_error'] for s in scores):.2f} peak mean transition error")
    return digest([records, scores, pairs, images])


def framing(row):
    name = row["id"]
    x, y, z = row["head"]
    require(0 < z <= 1 and max(abs(x), abs(y)) < .96, f"{name}: head outside frame")
    require(0 <= row["offset"] < (.035 if name.endswith("-follow") else .32),
            f"{name}: camera missed resident")
    require(.85 <= row["visible"] <= 1, f"{name}: the head is obstructed")
    if name.endswith("-follow"):
        def clear(ndc):
            u, v, depth = ndc
            # Exclude the toolbar, the bottom dock, side icons and room
            # for the silhouette around the sample. Positive Y points up.
            return abs(u) < .81 and -.49 < v < .69 and 0 < depth <= 1

        require(clear(row["head"]), f"{name}: head covered by the interface")
        if name != "sleep-follow":
            subject = row.get("context")
            social = name in {"talk-follow", "gift-follow", "hug-follow", "propose-follow"}
            require(subject and subject["face"] is social
                    and clear(subject["ndc"]), f"{name}: missing or cropped activity")
            radius = .055 if subject["face"] else .011 if name == "call-follow" else .033
            require(abs(subject["radius"] - radius) < 1e-6, f"{name}: changed visibility sample")
            require(.85 <= subject["visible"] <= 1, f"{name}: obstructed activity")
            if name in {"gift-follow", "propose-follow"}:
                prop = row.get("offered")
                radius = .019 if name == "propose-follow" else .033
                require(prop and clear(prop["ndc"]) and abs(prop["radius"] - radius) < 1e-6
                        and .85 <= prop["visible"] <= 1, f"{name}: cannot see the gift or ring case")
    if name.startswith("eat"):
        require(row["seat"] and row["seat"]["id"] > 0, f"{name}: missing chair")
    if name.startswith("drink"):
        require(len(set(row["drawn"])) >= 2, f"{name}: missing kettle or supporting island")
    if name not in {"walk", "stairs"}:
        required = set()
        if "Item" in row["target"]:
            required.add(row["target"]["Item"])
        if row["seat"]:
            required.add(row["seat"]["id"])
        if name.startswith("eat"):
            require(len(required) == 2, f"{name}: expected a table and a separate chair")
        require(required <= set(row["supports"]) == set(row["drawn"]),
                f"{name}: cutaway removed furniture in use")


def motion(samples):
    # Real-time play is one simulated minute per second. Measure the actual
    # turn and posed head between samples taken 1/32 of a minute apart.
    limits = {"head": .127, "root": .074, "angle": .243}
    require(len(samples) >= 320, "Missing continuous movement")
    for name in ACTIVITIES:
        require(sum(row["activity"] == name for row in samples) >= 32,
                f"Missing route to {name}")
    for name in ("snack", "drink"):
        held = [r["reach"] for r in samples if r["activity"] == name and r.get("reach")]
        require(len(held) >= 96, f"{name}: need three seconds with an object in hand")

        def travel(key):
            values = [v[key] for v in held]
            require(all(map(isfinite, values)), f"{name}: invalid motion")
            return max(values) - min(values)

        require(travel("held") > .18, f"{name}: hand never rose to the face")
        require(travel("span") < .001 and travel("focus") < .035,
                f"{name}: the lens moved with the hand")
    for bone, limit in limits.items():
        require(all(0 <= row[bone] <= limit for row in samples),
                f"Discontinuity in {bone} movement")
        require(max(row[bone] for row in samples) > .02, f"No motion for {bone}")


def motion_reel(folder, samples, required=False):
    """Every take starts on arrival, then advances two 32 Hz samples per image."""
    index = folder / "motion" / "index.json"
    if not required and not index.exists():
        return None
    require(index.is_file(), "Record --verify-actions with --record-motion for visual review")
    clips = read(index)
    require(len(clips) == len(ACTIVITIES) and {c["id"] for c in clips} == set(ACTIVITIES),
            "Incomplete motion recording")
    frames = {}
    for clip in clips:
        name, count, start = clip["id"], clip["count"], clip["start"]
        # A single second would miss the exchange, raising the instrument
        # or lowering a cup back to the table.
        duration = {"gift": 3, "hug": 2, "propose": 3, "guitar": 3, "violin": 3,
                    "drink": 4, "snack": 4}.get(name, 1)
        require(clip["fps"] == 16 and type(count) is int and 16 * duration <= count <= 160 and
                type(start) is int and start >= 0 and start + 2 * count <= len(samples),
                f"{name}: bad animation sample rate or duration")
        require(all(row["activity"] == name for row in samples[start:start+2*count]),
                f"{name}: motion samples do not match take")
        hashes = [png(index.parent / f"{name}-{i:03}.png", (896, 720)) for i in range(count)]
        require(len(set(hashes)) >= .9 * count, f"{name}: repeated frames")
        frames[name] = hashes
    print(f"{len(clips)} continuous clips   {sum(map(len, frames.values()))} recorded frames")
    return digest([clips, frames])


def original(work, resident):
    wall = work["wall"]
    signature = wall["original"]
    require(0 < work["elapsed"] < 74 and wall["at"] is not None and
            work["picture"] == wall["product"] and signature["maker"] == resident == work["maker"],
            "The painter, subject or location of the retained piece changed")
    require(0 < work["appraisal"] == signature["appraisal"] ==
            work["sold_balance"] - work["kept_balance"], "The painting paid out incorrectly")


def activities(folder, require_reel=False):
    folder = folder / "actions"
    rows = read(folder / "activity.json")
    expected = {name + suffix for name in ACTIVITIES
                for suffix in ("", "-side", "-follow")} | {"walk", "stairs"}
    require(len(rows) == len(expected) and expected == {r["id"] for r in rows},
            "Incomplete activity review")
    images = {}
    for row in rows:
        name = row["id"]
        framing(row)
        require(row["file"] == name + ".png", f"{name}: incorrect scene")
        images[name] = png(folder / row["file"], (896, 720))
    require(len(set(images.values())) == len(rows), "Repeated activity captures")
    require(len({r["resident"] for r in rows}) == 1 and len({r["level"] for r in rows}) >= 2,
            "Expected a resident to use two storeys")
    print(f"{len(rows)} activity views   {min(r['visible'] for r in rows):.1%} minimum head visibility")
    samples = read(folder / "motion.json")
    motion(samples)
    print(f"{len(samples):,} successive 32 Hz motion samples")
    art = folder / "artwork"
    result = read(art / "result.json")
    original(result, rows[0]["resident"])
    painted = [png(art / f"{name}.png", (896, 720)) for name in ("halfway", "resumed", "finishing")]
    require(painted[0] != painted[-1], "No change on the easel")
    reel = motion_reel(folder, samples, require_reel)
    return digest([rows, images, samples, result, painted, reel])


def review(data, evidence):
    require(data["candidate"] == evidence, "The review is for a different set of captures")
    require(data["blockers"] == [], "Unresolved visual or interaction blockers")
    scores = data["ratings"]
    require(all(type(scores[k]) is int and scores[k] in (4, 5) for k in RATINGS), "An art or navigation rating is below 4 of 5")
    answers = data.get("expressions")
    require(data.get("revealed") is True and isinstance(answers, list)
            and len(answers) == len(EXPRESSIONS)
            and all(value in EXPRESSIONS or value == "Unclear" for value in answers),
            "Complete the blind expression test before sign-off")
    hits = sum(a == b for a, b in zip(answers, EXPRESSIONS))
    require(hits >= EXPRESSION_MINIMUM, f"Only {hits} expressions recognized, need {EXPRESSION_MINIMUM}")
    players = data["playtests"]
    aliases = {" ".join(p["alias"].casefold().split()) for p in players if isinstance(p["alias"], str)}
    require(len(players) >= 5 and "" not in aliases and len(aliases) == len(players),
            "Five distinct first-time players are needed for the usability sample")
    passed = 0
    for task, limit in TIMES.items():
        success = 0
        for player in players:
            seconds = player["seconds"][task]
            if seconds is not None:
                require(type(seconds) in (int, float) and 0 < seconds < float("inf"), "Invalid playtest time")
                success += seconds <= limit
        require(success >= .8 * len(players), f"Too few players completed {task} unaided")
        passed += success
    require(passed >= .9 * len(players) * len(TIMES), "Below 90% timed task success")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--ui", type=Path, action="append", default=[])
    parser.add_argument("--people", type=Path)
    parser.add_argument("--actions", type=Path)
    parser.add_argument("--review", type=Path)
    parser.add_argument("--require-review", action="store_true")
    args = parser.parse_args()
    if not (args.ui or args.people or args.actions):
        parser.error("Supply --ui, --people or --actions")
    checked = dict(ui(path) for path in args.ui)
    require(len(checked) == len(args.ui), "Repeated test resolution")
    portraits = people(args.people) if args.people else None
    live = activities(args.actions, args.require_review or bool(args.review)) if args.actions else None
    evidence = digest([sorted(checked.items()), portraits, live])
    print(f"Automated checks passed   {evidence}")
    if args.require_review or args.review:
        require(portraits and live and {(1130, 755), (1920, 1080), (3840, 2160)} <= checked.keys(),
                "Candidate review needs all three UI sizes, portraits and activity scenes")
        require(args.review, "No human review supplied")
        review(read(args.review), evidence)
        print("Human review and player task thresholds met")
    else:
        print("Human visual and usability review unverified")


if __name__ == "__main__":
    try:
        main()
    except (ValueError, TypeError, KeyError, IndexError, OSError, struct.error) as exc:
        raise SystemExit(f"FAILED   {exc}") from exc
