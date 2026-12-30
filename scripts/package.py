"""Build and smoke-test a native Annex ZIP on a Windows, Linux or macOS host."""

import argparse
import hashlib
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


def windows(exe, work, dest, label, features):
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
    subprocess.run(
        ["cargo", "rustc", "--locked", "--release", "--bin", "annex", *features,
         "--features", "windowed", "--", "-C", f"link-arg={work / 'Annex.res'}"],
        cwd=ROOT, check=True,
    )
    app = dest / f"{label}.exe"
    shutil.copy2(exe, app)
    return app


def macos(exe, work, dest, version, label, edition):
    bundle = dest / f"{label}.app"
    inside = bundle / "Contents"
    (inside / "Resources").mkdir(parents=True)
    (inside / "MacOS").mkdir()
    app = inside / "MacOS" / label
    shutil.copy2(exe, app)
    shutil.copy2(work / "Annex.icns", inside / "Resources")
    suffix = ".city" if edition == "city" else ".households"
    (inside / "Info.plist").write_bytes(plistlib.dumps({
        "CFBundleExecutable": label, "CFBundleIdentifier": "com.github.jdiller-86.annex" + suffix,
        "CFBundleIconFile": "Annex.icns", "CFBundleName": label,
        "CFBundlePackageType": "APPL", "CFBundleShortVersionString": version.split("-")[0],
        "CFBundleVersion": version.split("-")[0], "NSHighResolutionCapable": True,
    }))
    subprocess.run(["codesign", "--force", "--sign", "-", bundle], check=True)
    subprocess.run(["codesign", "--verify", "--strict", bundle], check=True)
    return app


def guides(dest, city):
    guide = (ROOT / "docs/quick-start.txt").read_text(encoding="utf-8")
    if city:
        guide = (guide.replace("Annex.exe", "Annex City.exe")
                 .replace("Annex.app", "Annex City.app")
                 .replace(r".\Annex City.exe", r'& ".\Annex City.exe"')
                 .replace("./annex", "./annex-city"))
    else:
        guide = guide.replace("live in Annex under", "live in Annex/Households under")
        shutil.copy2(ROOT / "docs/household-quick-start.txt", dest / "Households.txt")
    (dest / "Quick start.txt").write_text(guide, encoding="utf-8")


def package(edition, host, machine, exe, work, revision):
    city = edition == "city"
    features = ["--no-default-features"] if city else []
    cargo = json.loads(read("cargo", "metadata", "--locked", "--format-version", "1",
                            "--filter-platform", host, *features))
    version = next(p["version"] for p in cargo["packages"] if p["name"] == "annex")
    label = "Annex City" if city else "Annex"
    name = f"{label.replace(' ', '-')}-{NAMES[SYSTEM]}-{machine}"
    dest = work / name
    dest.mkdir()
    if SYSTEM == "Windows":
        app = windows(exe, work, dest, label, features)
    else:
        subprocess.run(["cargo", "build", "--locked", "--release", *features], cwd=ROOT, check=True)
        if SYSTEM == "Darwin":
            app = macos(exe, work, dest, version, label, edition)
        else:
            app = dest / ("annex-city" if city else "annex")
            shutil.copy2(exe, app)
            shutil.copy2(work / "Annex.png", dest)
    (dest / "Third-party notices.txt").write_text(notices(cargo["packages"]), encoding="utf-8")
    guides(dest, city)
    shutil.copy2(ROOT / "LICENSE", dest / "License.txt")
    info = f"Annex {version}\n{'City' if city else 'City & Households'}\n{host}\n{revision}\n"
    (dest / "Build.txt").write_text(info, encoding="utf-8")
    archive = work / f"{name}.zip"
    with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED, compresslevel=7) as out:
        for path in sorted(dest.rglob("*")):
            if path.is_file():
                out.write(path, path.relative_to(work))

    # Exercise the exact files a player will receive, after compression.
    extracted = work / "extracted"
    with zipfile.ZipFile(archive) as bundle:
        entry = app.relative_to(work).as_posix()
        mode = bundle.getinfo(entry).external_attr >> 16
        bundle.extractall(extracted)
    app = extracted / entry
    if SYSTEM != "Windows":
        app.chmod(mode & 0o777)
    if SYSTEM == "Darwin":
        subprocess.run(["codesign", "--verify", "--strict", app.parents[2]], check=True)
    subprocess.run([app, "--playtest"], cwd=app.parent, check=True)
    return archive, app


def check_editions(apps, folder):
    folder.mkdir()
    city = folder / "bundle-city.annex"
    home = folder / "bundle-household.annex"

    def verify(edition):
        subprocess.run([apps[edition], "--verify-package", edition, folder], cwd=folder, check=True)

    if "city" in apps:
        verify("city")
        original = city.read_bytes()
    if "households" in apps:
        verify("households")
        if not home.stat().st_size:
            raise RuntimeError("The household save is empty")
        if "city" in apps:
            if city.read_bytes() != original:
                raise RuntimeError("Import changed the original city")
            verify("city")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--edition", choices=["city", "households", "both"], default="both")
    parser.add_argument("--output", type=Path, default=ROOT / "artifacts")
    args = parser.parse_args()
    editions = ["city", "households"] if args.edition == "both" else [args.edition]
    host = next(s.split()[1] for s in read("rustc", "-vV").splitlines() if s.startswith("host:"))
    machine = {"x86_64": "x64", "aarch64": "arm64"}.get(host.split("-")[0], host.split("-")[0])
    target = Path(json.loads(read("cargo", "metadata", "--locked", "--format-version", "1",
                                  "--no-deps"))["target_directory"])
    exe = target / "release" / ("annex.exe" if SYSTEM == "Windows" else "annex")
    revision = read("git", "rev-parse", "HEAD")
    if read("git", "status", "--porcelain", "--untracked-files=no"):
        revision += " (local changes)"
    # Reports produced by the extracted game should identify the exact source
    # in Build.txt even when a developer has set a different local revision.
    os.environ["ANNEX_REVISION"] = revision
    build = ["cargo", "build", "--release", "--locked"]
    subprocess.run(build, cwd=ROOT, check=True)
    with tempfile.TemporaryDirectory(dir=target) as staging:
        work = Path(staging)
        subprocess.run([exe, "--export-icons", work], cwd=work, check=True)
        archives = []
        apps = {}
        try:
            for edition in editions:
                archive, apps[edition] = package(edition, host, machine, exe, work, revision)
                archives.append(archive)
            check_editions(apps, work / "saves")
        finally:
            # Leave the developer's normal command-line game in target/release.
            if SYSTEM == "Windows" or editions[-1] == "city":
                subprocess.run(build, cwd=ROOT, check=True)
        args.output.mkdir(parents=True, exist_ok=True)
        hashes = []
        for archive in archives:
            path = args.output / archive.name
            shutil.copy2(archive, path)
            hashes.append(f"{hashlib.sha256(path.read_bytes()).hexdigest()}  {path.name}\n")
            print(path)
        (args.output / "Annex-SHA256.txt").write_text("".join(hashes), encoding="ascii", newline="\n")


if __name__ == "__main__":
    main()
