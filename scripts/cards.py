"""Photograph the build menu cards and pack them into src/hud/samples/cards.png.

Build the game first, then run `python scripts/cards.py`. FFmpeg does the
scaling. The views come from the `card_views` test, which lists the services,
roads and interchanges in the sample cities.
"""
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
    ("street", "--town", (-448, -500, 50, 27, 66)),
    ("avenue", "--town", (-446, -288, 56, 27, 66)),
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
    ("school", "--town", (-436, -266, 36, 25, 212)),
    ("park", "--town", (-300, -166, 34, 30, 32)),
    ("bus", "--town", (-557, -297, 13, 15, 34)),
    ("metro", "--alder", (478, -650, 17, 16, 34)),
    *((f"facility-{i}", f"--camera facility-{i}", None) for i in range(10,29)),
    ("office", "--camera offices", (0,-228,155,25,30)),
]


def shoot(job, folder):
    index, (name, city, view) = job
    out = folder / f"{index:02}.png"
    command = [str(GAME), *city.split()]
    if view:
        command += ["--view", ",".join(str(v) for v in view)]
    command += ["--hour", "15", "--season", "summer", "--weather", "clear", "--clean"]
    command += ["--size", "1152x720", "--save-path", str(folder / "none.annex")]
    result = subprocess.run([*command, "--capture", str(out)], capture_output=True, text=True)
    if result.returncode:
        raise SystemExit(f"{name}: {result.stderr[-400:]}")


def main():
    with tempfile.TemporaryDirectory() as temporary:
        folder = Path(temporary)
        with ThreadPoolExecutor(3) as pool:
            list(pool.map(lambda job: shoot(job, folder), enumerate(VIEWS)))
        rows = len(VIEWS) // COLUMNS
        # Small pictures need stronger edges and a little more light.
        look = f"scale={CELL[0]}:{CELL[1]}:flags=lanczos,unsharp=3:3:0.5,eq=brightness=0.02:saturation=1.10"
        target = ROOT / "src/hud/samples/cards.png"
        subprocess.run(
            ["ffmpeg", "-y", "-loglevel", "error", "-framerate", "1", "-i", str(folder / "%02d.png"),
             "-vf", f"{look},tile={COLUMNS}x{rows}", "-frames:v", "1", "-pix_fmt", "rgba", str(target)],
            check=True,
        )
        print(target)


if __name__ == "__main__":
    main()
