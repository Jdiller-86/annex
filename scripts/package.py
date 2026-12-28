"""Build and smoke-test a native Annex ZIP on a Windows, Linux or macOS host."""

import json
import os
import platform
import plistlib
import shutil
import subprocess
import tempfile
import zipfile
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
SYSTEM = platform.system()
NAMES = {"Darwin": "macOS", "Linux": "Linux", "Windows": "Windows"}


def read(*args):
    return subprocess.check_output(args, cwd=ROOT, encoding="utf-8").strip()


def notices(packages):
    """Retain crate authors, source links, license files and embedded font notices."""
    out = ["Annex   /   Rust dependency and typeface notices\n"]
    files = {}
    for pkg in sorted(packages, key=lambda p: (p["name"], p["version"])):
        if not pkg["source"]:
            continue
        name = pkg["name"] + " " + pkg["version"]
        directory = Path(pkg["manifest_path"]).parent
        out.extend([name, pkg["license"] or "", ", ".join(pkg["authors"]), pkg["repository"] or ""])
        for path in sorted(directory.rglob("*")):
            font = pkg["name"] == "epaint_default_fonts" and path.suffix == ".txt"
            if not font and not path.name.upper().startswith(
                ("LICENSE", "LICENCE", "COPYING", "COPYRIGHT", "NOTICE", "UNLICENSE")
            ):
                continue
            if not path.is_file() or path.suffix in {".rs", ".toml", ".ttf", ".html"}:
                continue
            data = path.read_bytes()
            if b"\0" not in data:
                text = data.decode("utf-8", errors="replace").strip()
                if text:
                    files.setdefault(text, []).append(f"{name} / {path.name}")
        out.append("")
    for body, names in files.items():
        out.extend(["=" * 76, *names, "", body, ""])
    return "\n".join(out)


def windows(exe, work, dest):
    # MSVC ships rc.exe with the Windows SDK. The icon is generated from
    # the same strokes used in the HUD without an extra build dependency.
    rc = shutil.which("rc.exe")
    if not rc:
        kits = Path(os.environ["ProgramFiles(x86)"]) / "Windows Kits/10/bin"
        candidates = sorted(kits.glob("10.*/x64/rc.exe"))
        if not candidates:
            raise SystemExit("Install the Windows 10/11 SDK to package the desktop icon.")
        rc = candidates[-1]
    script = work / "Annex.rc"
    script.write_text('1 ICON "Annex.ico"\n', encoding="ascii")
    subprocess.run([rc, "/nologo", "Annex.rc"], cwd=work, check=True)
    try:
        subprocess.run(
            ["cargo", "rustc", "--locked", "--release", "--bin", "annex",
             "--features", "windowed", "--", "-C", f"link-arg={work / 'Annex.res'}"],
            cwd=ROOT, check=True,
        )
        app = dest / "Annex.exe"
        shutil.copy2(exe, app)
    finally:
        # Keep the development binary usable as a command-line tool.
        subprocess.run(["cargo", "build", "--release", "--locked"], cwd=ROOT, check=True)
    return app


def macos(exe, work, dest, version):
    bundle = dest / "Annex.app"
    inside = bundle / "Contents"
    (inside / "Resources").mkdir(parents=True)
    (inside / "MacOS").mkdir()
    app = inside / "MacOS" / "Annex"
    shutil.copy2(exe, app)
    shutil.copy2(work / "Annex.icns", inside / "Resources")
    (inside / "Info.plist").write_bytes(plistlib.dumps({
        "CFBundleExecutable": "Annex", "CFBundleIdentifier": "com.github.jdiller-86.annex",
        "CFBundleIconFile": "Annex.icns", "CFBundleName": "Annex",
        "CFBundlePackageType": "APPL", "CFBundleShortVersionString": version.split("-")[0],
        "CFBundleVersion": version.split("-")[0], "NSHighResolutionCapable": True,
    }))
    subprocess.run(["codesign", "--force", "--sign", "-", bundle], check=True)
    subprocess.run(["codesign", "--verify", "--strict", bundle], check=True)
    return app


def main():
    host = next(s.split()[1] for s in read("rustc", "-vV").splitlines() if s.startswith("host:"))
    machine = {"x86_64": "x64", "aarch64": "arm64"}.get(host.split("-")[0], host.split("-")[0])
    name = f"Annex-{NAMES[SYSTEM]}-{machine}"
    subprocess.run(["cargo", "build", "--release", "--locked"], cwd=ROOT, check=True)
    cargo = json.loads(read("cargo", "metadata", "--locked", "--format-version", "1",
                            "--filter-platform", host))
    target = Path(cargo["target_directory"])
    exe = target / "release" / ("annex.exe" if SYSTEM == "Windows" else "annex")
    version = next(p["version"] for p in cargo["packages"] if p["name"] == "annex")
    folder = ROOT / "artifacts"
    folder.mkdir(exist_ok=True)
    archive = folder / f"{name}.zip"
    with tempfile.TemporaryDirectory(dir=target) as staging:
        work = Path(staging)
        dest = work / name
        dest.mkdir()
        subprocess.run([exe, "--export-icons", work], cwd=work, check=True)
        if SYSTEM == "Windows":
            app = windows(exe, work, dest)
        elif SYSTEM == "Darwin":
            app = macos(exe, work, dest, version)
        else:
            app = dest / "annex"
            shutil.copy2(exe, app)
            shutil.copy2(work / "Annex.png", dest)
        (dest / "Third-party notices.txt").write_text(notices(cargo["packages"]), encoding="utf-8")
        shutil.copy2(ROOT / "docs/quick-start.txt", dest / "Quick start.txt")
        shutil.copy2(ROOT / "LICENSE", dest / "License.txt")
        info = f"Annex {version}\n{host}\n{read('git', 'rev-parse', 'HEAD')}\n"
        (dest / "Build.txt").write_text(info, encoding="utf-8")
        subprocess.run([app, "--playtest"], cwd=dest, check=True)
        with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED, compresslevel=7) as out:
            for path in sorted(dest.rglob("*")):
                if path.is_file():
                    out.write(path, path.relative_to(work))
    print(archive)


if __name__ == "__main__":
    main()
