"""Record one Annex build offscreen and open its evidence as a portable local file.

    python scripts/review_households.py artifacts/review --record target/release/annex.exe
    python scripts/review_households.py artifacts/review --review answers.json

No network, pointer, desktop window or launcher. Opening index.html is optional.
"""
import argparse
from hashlib import sha256
import json
from pathlib import Path
import re
import struct
import subprocess

import check_households as check
from check_households import digest, read, require

SIZES = ("1130x755", "1920x1080", "3840x2160")
PROTOCOL = 2
CHECKS = {
    "anatomy": "Hands meet tools. Feet carry weight. Faces and bodies read naturally from the front, side and across ages.",
    "faces": "The same person is recognizable in the editor and at home. Expressions read without their captions.",
    "motion": "Watch every clip at speed and step through contacts. No jumps, skating feet or props moving through the hands.",
    "clothing": "Check cuffs, collars, hair, glasses and skirts while standing, bending and sitting. Materials stay distinct.",
    "navigation": "Common actions are discoverable. Going back is predictable. The two modes keep their own tools.",
    "legibility": "Read controls and status at all three sizes. Look for truncation, low contrast, overlap and covered targets.",
}
PROMPTS = {
    "resident": "Switch control to a different person in this home.",
    "meal": "Ask the selected person to get something to eat.",
    "conversation": "Ask them to talk to someone else in the home.",
    "cancel": "Cancel the action the selected person is doing.",
    "edit": "Change this person's hairstyle and keep the change.",
    "sofa": "Buy a sofa, place it in the lounge and keep the purchase.",
    "door": "Add a door in a clear section of an interior wall and keep the change.",
    "return_to_city": "Go back to managing the city without quitting the game.",
}


def identity(exe):
    with exe.open("rb") as source:
        h = sha256()
        for block in iter(lambda: source.read(1024 * 1024), b""):
            h.update(block)
    return h.hexdigest()


def runs():
    for size in SIZES:
        yield size, ["--verify-households", "--size", size]
    yield "cast", ["--verify-people"]
    yield "home", ["--verify-actions", "--record-motion"]


def validate(root, section):
    folder = root / section
    if section == "cast":
        return check.people(folder)
    if section == "home":
        return check.activities(folder, require_reel=True)
    size, result = check.ui(folder)
    require("x".join(map(str, size)) == section, f"{section} has the wrong resolution")
    return result


def write_json(path, data):
    temporary = path.with_suffix(".partial")
    temporary.write_text(json.dumps(data, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    temporary.replace(path)


def record(root, exe, manifest):
    """Allow an interrupted capture to continue only on identical inputs."""
    executable = identity(exe)
    if manifest.is_file():
        meta = read(manifest)
        require(meta["protocol"] == PROTOCOL and meta["game"] == executable,
                "Use an empty output folder for a different build or protocol")
    else:
        require(not any(root.iterdir()), "Choose a new or empty output folder")
        meta = dict(game=executable, protocol=PROTOCOL, sections={})
        write_json(manifest, meta)
    for section, options in runs():
        if section in meta["sections"]:
            require(validate(root, section) == meta["sections"][section],
                    f"{section} changed after recording. Use a new output folder.")
            continue
        require(identity(exe) == executable, "The executable changed during recording")
        folder = root / section
        print(f"Recording {section}", flush=True)
        folder.mkdir(exist_ok=True)
        cmd = [str(exe), *options, "--evidence", str(folder),
               "--save-path", str(folder / "review.annex"),
               "--capture", str(folder / "offscreen-only.png")]
        subprocess.run(cmd, check=True)
        require(identity(exe) == executable, "The executable changed during recording")
        meta["sections"][section] = validate(root, section)
        write_json(manifest, meta)
    return meta


def verify(root, manifest):
    meta = read(manifest)
    require(meta["protocol"] == PROTOCOL and re.fullmatch("[0-9a-f]{64}", meta["game"]),
            "Unknown review format or missing game identity")
    results = {key: validate(root, key) for key, _ in runs()}
    require(results == meta["sections"], "Evidence changed after recording")
    return meta


def details(root, meta):
    require(check.RATINGS == CHECKS.keys() and check.TIMES.keys() == PROMPTS.keys(),
            "Scoring guide and checker are out of sync")
    scenes = {}
    for size in SIZES:
        rows = read(root / size / "replay.json")
        require({r["scene"] for r in rows} == set(check.SCENES), f"{size} scene list changed")
        scenes[size] = {r["scene"]: len(r["ui"]["controls"]) for r in rows}
    models = []
    for item in read(root / "cast/people/inspection.json"):
        person = item["case"]
        if item["angle"] == "front" and person["id"].startswith("r"):
            look = person["look"]
            models.append(dict(id=person["id"], age=person["age"], seed=person["seed"],
                               hair=look["hair"], glasses=look["glasses"], beard=look["beard"]))
    return dict(candidate=digest(meta), game=meta["game"], people=models,
                sizes=list(SIZES), scenes=scenes, expressions=check.EXPRESSIONS,
                expressionMinimum=check.EXPRESSION_MINIMUM,
                clips=read(root / "home/actions/motion/index.json"),
                ratings=CHECKS, limits=check.TIMES, prompts=PROMPTS)


def page(data):
    template = Path(__file__).with_name("household_review.html").read_text(encoding="utf-8")
    payload = json.dumps(data, ensure_ascii=True, allow_nan=False).replace("<", "\\u003c")
    require(template.count("%%ANNEX%%") == 1, "Corrupt review template")
    return template.replace("%%ANNEX%%", payload)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("output", type=Path)
    parser.add_argument("--record", type=Path, help="Record or resume with this executable")
    parser.add_argument("--game", type=Path, help="Also compare an extracted executable to the one tested")
    parser.add_argument("--review", type=Path, help="Check a moderator's exported JSON")
    parser.add_argument("--require-review", action="store_true")
    args = parser.parse_args()
    root = args.output.resolve()
    manifest = root / "recording.json"
    if args.record:
        root.mkdir(parents=True, exist_ok=True)
        meta = record(root, args.record.resolve(strict=True), manifest)
    else:
        meta = verify(root, manifest)
    if args.game:
        require(meta["game"] == identity(args.game), "Executable differs from the recorded build")
    data = details(root, meta)
    output = root / "index.html"
    output.write_text(page(data), encoding="utf-8")
    print(f"Automated checks passed   {data['candidate']}\nReview kit   {output}")
    if args.review:
        check.review(read(args.review), data["candidate"])
        print("Human review and timed task thresholds met")
    elif args.require_review:
        raise ValueError("No human review supplied")
    else:
        print("Human visual and usability review unverified")


if __name__ == "__main__":
    try:
        main()
    except (ValueError, TypeError, KeyError, IndexError, OSError, struct.error,
            subprocess.CalledProcessError) as exc:
        raise SystemExit(f"FAILED   {exc}") from exc
