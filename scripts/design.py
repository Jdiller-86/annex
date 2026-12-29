"""Internal plan workshop. Run without arguments for the drawing board.

    python scripts/design.py --check
    python scripts/design.py --plan "Birch Lawn" --site corner --render
    python scripts/design.py --draft sample.json --site hill --render --view roof

A draft is one plan object. A matching name temporarily replaces a page.
Command-line previews never modify the source catalogue or a player save.
Only the drawing board's Save action writes a validated source page.
"""

import argparse
import atexit
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
from copy import deepcopy
from functools import cache

ROOT = Path(__file__).resolve().parents[1]
LIBRARY = ROOT / "src/architecture/plans"
WORK = ROOT / "artifacts/designs"
LIBRARIES = ("houses.json", "buildings.json")
SITES = ("standard", "narrow", "wide", "corner", "hill")
STYLES = ("Heritage", "Garden", "Contemporary")
DEFAULT_VIEWS = ("front", "entry", "garden", "roof", "street", "dusk")
VIEWS = DEFAULT_VIEWS + ("rear", "evening")
TEST = "architecture::plans::review::render_design"


def load(path):
    return json.loads(path.read_text(encoding="utf-8"))


def dump(value):
    return json.dumps(value, ensure_ascii=False, allow_nan=False)


def pages_text(pages):
    """Keep each floor on one line so adjoining rooms stay legible in a diff."""
    out = []
    for page in pages:
        lines = ['    "' + key + '": ' + dump(page[key]) for key in ("name", "ground", "upper")]
        lines[2] = lines[2].replace('"upper": ', '"upper":  ')
        props = [f"      {dump(key)}: {dump(value)}" for key, value in page["build"].items()]
        lines.append('    "build": {\n' + ",\n".join(props) + "\n    }")
        out.append("  {\n" + ",\n".join(lines) + "\n  }")
    return "[\n" + ",\n".join(out) + "\n]\n"


def replace_page(library, page, old_name=None):
    updated = deepcopy(library)
    file = LIBRARIES[int("use" in page["build"])]
    entries = updated[file]
    for i, row in enumerate(entries):
        if row["name"] == (old_name or page["name"]):
            entries[i] = deepcopy(page)
            break
    else:
        if old_name:
            raise ValueError("The original design was removed or changed type. Reload the book.")
        entries.append(deepcopy(page))
    return updated, file


def library_at(folder=LIBRARY):
    return {file: load(folder / file) for file in LIBRARIES}


def save_source(expected, library, file, folder=LIBRARY):
    """Write a single validated page set and preserve concurrent edits."""
    source = folder / file
    content = pages_text(library[file])
    if json.loads(content) != library[file]:
        raise ValueError("Cannot express these fields in the catalogue format")
    with tempfile.TemporaryDirectory(dir=folder) as temp:
        candidate = Path(temp) / file
        candidate.write_text(content, encoding="utf-8", newline="\n")
        if library_at(folder) != expected:
            raise ValueError("The plan book changed on disk. Reload before saving.")
        os.replace(candidate, source)


@cache
def executable():
    """Compile once per session. Draft changes live only in the test process."""
    build = subprocess.run(
        ["cargo", "test", "--release", "--locked", "--bin", "annex",
         "--no-run", "--message-format=json"],
        cwd=ROOT, capture_output=True, text=True, encoding="utf-8", errors="replace"
    )
    errors = []
    program = None
    for line in build.stdout.splitlines():
        message = json.loads(line)
        if message["reason"] == "compiler-message":
            errors.append(message["message"]["rendered"])
        if message.get("executable") and message["target"]["name"] == "annex":
            program = message["executable"]
    if build.returncode or not program:
        raise RuntimeError("\n".join(errors) + build.stderr)
    if os.name == "nt":
        # Windows holds a running image open. Let Cargo relink its test
        # binary even while this workshop is rendering a neighbourhood.
        session = tempfile.TemporaryDirectory(prefix="annex-workshop-bin-")
        atexit.register(session.cleanup)
        program = shutil.copy2(program, session.name)
    return program


def review(library, study=None, output=None):
    """Use the game's validator, mesher, renderer and terrain on an isolated page."""
    with tempfile.TemporaryDirectory(prefix="annex-plan-") as tmp:
        folder = Path(tmp)
        for name, book in [*library.items(), ("study.json", study)]:
            (folder / name).write_text(dump(book), encoding="utf-8")
        result = subprocess.run(
            [executable(), "--ignored", "--exact", TEST, "--nocapture"],
            cwd=ROOT, env=dict(os.environ, ANNEX_STUDIO=tmp),
            capture_output=True, text=True, encoding="utf-8", errors="replace",
        )
        report = folder / "result.json"
        if result.returncode or not report.exists():
            raise RuntimeError(result.stderr + result.stdout)
        info = load(report)
        if "error" in info:
            raise ValueError(info["error"])
        if study is not None:
            output.mkdir(parents=True, exist_ok=True)
            for view in info["views"]:
                shutil.copyfile(folder / f"{view}.png", output / f"{view}.png")
            (output / "study.json").write_text(
                json.dumps({**study, **info}, indent=2) + "\n",
                encoding="utf-8",
            )
        return info


def paint(page, floor, x, z, brush):
    """Move a door, pair a stair, or replace a room. Return an undoable copy."""
    change = deepcopy(page)
    other = "ground" if floor == "upper" else "upper"

    def put(level, col, row, symbol):
        old = change[level][row]
        change[level][row] = old[:col] + symbol + old[col + 1:]

    if brush in "EG":
        row = 0 if brush == "E" else len(page["ground"]) - 1
        if floor != "ground" or z != row:
            raise ValueError("Put the entry along the street or the rear door along the garden.")
        for col, symbol in enumerate(page["ground"][row]):
            if symbol == brush:
                put("ground", col, row, "H")
    if brush == "S":
        put(other, x, z, "S")
    elif page[floor][z][x] == "S":
        put(other, x, z, "H")
    put(floor, x, z, brush)
    return change


def dimensions(value):
    try:
        w, h = map(int, value.lower().split("x"))
        if min(w, h) >= 240 and max(w, h) <= 4096:
            return [w, h]
    except ValueError:
        pass
    raise argparse.ArgumentTypeError("Use WIDTHxHEIGHT. Each side must be 240 to 4096 pixels.")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    action = parser.add_mutually_exclusive_group()
    action.add_argument("--check", action="store_true", help="validate without a GPU")
    action.add_argument("--render", action="store_true", help="write game views to --out and exit")
    action.add_argument("--list", action="store_true", help="print the available plans")
    select = parser.add_mutually_exclusive_group()
    select.add_argument("--plan", help="design name")
    select.add_argument("--draft", type=Path, help="one temporary page in JSON")
    parser.add_argument("--site", choices=SITES, default=SITES[0])
    parser.add_argument("--style", choices=STYLES, default=STYLES[0])
    parser.add_argument("--variant", type=int, choices=range(16), default=0)
    parser.add_argument("--view", choices=VIEWS, action="append", help="repeat for multiple angles")
    parser.add_argument("--size", type=dimensions, default="1920x1080")
    parser.add_argument("--out", type=Path, default=WORK)
    args = parser.parse_args()
    source = library_at()
    library = source
    if args.draft:
        page = load(args.draft)
        library, _ = replace_page(source, page)
        args.plan = page["name"]
    names = [d["name"] for book in library.values() for d in book]
    if args.list:
        print("\n".join(names))
        return
    if args.check:
        print(dump(review(library)))
        return
    if args.plan and args.plan not in names:
        parser.error("Unknown design. Use --list to show available names.")
    study = dict(name=args.plan or names[0], site=args.site, style=args.style,
                 variant=args.variant, views=args.view or list(DEFAULT_VIEWS), size=args.size)
    if args.render:
        print(dump(review(library, study, args.out)))
    else:
        if args.draft:
            parser.error("Use --render or --check with a temporary draft.")
        from design_board import open_board
        open_board(source, study)


if __name__ == "__main__":
    try:
        main()
    except (KeyError, ValueError, TypeError, OSError, RuntimeError) as problem:
        sys.exit(str(problem))
