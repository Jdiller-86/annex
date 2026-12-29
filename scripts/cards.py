"""Photograph the build menu and the city picker in the game itself.

Build the game first, then run `python scripts/cards.py` for the dock or
add --cities to capture the six city picker views instead. FFmpeg scales
the dock cards. The picker uses native game captures.
"""
import argparse
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parent.parent
GAME = ROOT / "target/release" / ("annex.exe" if sys.platform == "win32" else "annex")
CELL = (192, 120)
COLUMNS = 5
# City, focus x, focus z, distance, pitch and yaw. The order is fixed by the dock.
VIEWS = [
    ("street", "--town", (-448, -500, 25, 31, 58)),
    ("avenue", "--town", (-446, -288, 34, 25, 64)),
    ("highway", "--crossroads", (-1792, -1030, 95, 26, 24)),
    ("diamond", "--crossroads", (-1792, 832, 300, 44, 36)),
    ("overpass", "--crossroads", (-1792, 96, 135, 27, 40)),
    ("ramps", "--crossroads", (-1792, -1376, 215, 40, 36)),
    ("housing", "--town", (-424, -470, 48, 30, 34)),
    ("commerce", "--stress", (-260, -180, 220, 24, 35)),
    ("industry", "--stress", (-60, -80, 95, 28, 40)),
    ("farm", "--camera farmyard", None),
    ("power", "--town", (-96, -22, 46, 24, 30)),
    ("water", "--town", (-36, -16, 60, 12, 32)),
    ("recycling", "--town", (-174, -22, 42, 27, 32)),
    ("fire", "--town", (-202, -266, 33, 24, 212)),
    ("police", "--town", (-322, -266, 33, 24, 212)),
    ("clinic", "--town", (-328, -311, 38, 22, 32)),
    ("school", "--town", (-436, -266, 25, 24, 200)),
    ("park", "--town", (-300, -166, 34, 30, 32)),
    ("bus", "--town", (-557, -297, 13, 15, 34)),
    ("metro", "--alder", (478, -650, 17, 16, 34)),
    *((f"facility-{i}", f"--camera facility-{i}", None) for i in range(10,29)),
    ("office", "--camera offices", (0,-228,155,25,30)),
]


SAMPLES = ROOT / "src/hud/samples"
CITIES = {
    "town": "--town --view -347,-253,70,29,22.5 --hour 15.4",
    "city": "--stress --camera street --hour 17.35 --season spring",
    "valley": "--spread --view -720,3400,330,28,33 --hour 16 --season autumn",
    "metropolis": "--metropolis --view -260,-180,362,33,22.5 --hour 14.4",
    "alder": "--alder --camera quay --season spring --hour 17.38",
    "crossroads": "--crossroads --view -1792,781,152,13,23 --hour 16.85 --season autumn",
}


def capture(name, args, out, resolution):
    command = [str(GAME), *args, "--clean", "--size", resolution]
    command += ["--save-path", str(out.with_suffix(".annex")), "--capture", str(out)]
    result = subprocess.run(command, capture_output=True, text=True)
    if result.returncode or not out.is_file():
        raise SystemExit(f"{name}: {result.stderr[-400:]}")


def shoot(job, folder):
    index, (name, city, view) = job
    out = folder / f"{index:02}.png"
    command = city.split()
    if view:
        command += ["--view", ",".join(str(v) for v in view)]
    command += ["--hour", "15", "--season", "summer", "--weather", "clear"]
    capture(name, command, out, "1152x720")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cities", action="store_true", help="Refresh the city picker")
    options = parser.parse_args()
    with tempfile.TemporaryDirectory() as temporary:
        folder = Path(temporary)
        if options.cities:
            for name, camera in CITIES.items():
                capture(name, camera.split(), folder / f"{name}.png", "400x400")
            # Keep the previous set intact if a capture fails.
            for name in CITIES:
                filename = f"{name}.png"
                (SAMPLES / filename).write_bytes((folder / filename).read_bytes())
                print(SAMPLES / filename)
            return
        with ThreadPoolExecutor(3) as pool:
            list(pool.map(lambda job: shoot(job, folder), enumerate(VIEWS)))
        rows = len(VIEWS) // COLUMNS
        # Small pictures need stronger edges and a little more light.
        look = f"scale={CELL[0]}:{CELL[1]}:flags=lanczos,unsharp=3:3:0.5,eq=brightness=0.02:saturation=1.10"
        target = folder / "cards.png"
        subprocess.run(
            ["ffmpeg", "-y", "-loglevel", "error", "-framerate", "1", "-i", str(folder / "%02d.png"),
             "-vf", f"{look},tile={COLUMNS}x{rows}", "-frames:v", "1", "-pix_fmt", "rgba", str(target)],
            check=True,
        )
        (SAMPLES / target.name).write_bytes(target.read_bytes())
        print(SAMPLES / target.name)


if __name__ == "__main__":
    main()
