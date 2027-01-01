# Révision 01/01/2027 - Quitter Rust, MSI Windows x64 par utilisateur.
# Usage sous MSYS2 UCRT64 : python -IB package.py --wix chemin/vers/wix.exe
# Les tests utilisent uniquement des profils et bureaux isolés.
import hashlib
import json
import os
import shutil
import subprocess
import tempfile
import tomllib
from argparse import ArgumentParser
from pathlib import Path

ROOT = Path(__file__).resolve().parent


def run(*args, cwd=ROOT, capture=False):
    return subprocess.run(
        args, cwd=cwd, check=True, stdout=subprocess.PIPE if capture else None
    ).stdout


def notices(metadata, version):
    texts = [
        f"Quitter {version} for Windows x64\nCopyright Nicolas Richard\nGPL-3.0-only",
        (
            ROOT / "LICENSE"
            if (ROOT / "LICENSE").is_file()
            else ROOT.parent / "LICENSE"
        ).read_text("utf8"),
    ]
    for pkg in sorted(metadata["packages"], key=lambda p: p["id"]):
        if pkg["id"] == metadata["resolve"]["root"]:
            continue
        if pkg["license"] not in {
            "MIT OR Apache-2.0",
            "MIT",
            "Unlicense OR MIT",
            "(MIT OR Apache-2.0) AND Unicode-3.0",
        }:
            raise ValueError(f"Unreviewed dependency: {pkg['id']}")
        base = Path(pkg["manifest_path"]).parent
        texts.append(
            f"{pkg['name']} {pkg['version']}\nhttps://crates.io/crates/{pkg['name']}/{pkg['version']}"
        )
        texts.append((base / "LICENSE-MIT").read_text("utf8"))
        if "Unicode-3.0" in pkg["license"]:
            texts.append((base / "LICENSE-UNICODE").read_text("utf8"))
    return "\n\n".join(texts)


def main():
    parser = ArgumentParser()
    parser.add_argument("--wix", type=Path, required=True)
    wix = parser.parse_args().wix.resolve(strict=True)
    version = tomllib.loads((ROOT / "Cargo.toml").read_text("utf8"))["package"][
        "version"
    ]
    metadata = json.loads(
        run(
            "cargo",
            "metadata",
            "--format-version=1",
            "--offline",
            "--locked",
            capture=True,
        )
    )
    target = Path(metadata["target_directory"])
    run("cargo", "test", "--offline", "--locked", "--", "--test-threads=1")
    run("cargo", "build", "--offline", "--locked", "--release")
    exe = target / "release" / "Quitter.exe"
    output = target / "package"
    output.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=output) as temp:
        stage = Path(temp)
        shutil.copyfile(exe, stage / exe.name)
        shutil.copyfile(ROOT / "Quitter.wxs", stage / "Quitter.wxs")
        (stage / "resources").mkdir()
        shutil.copyfile(ROOT / "resources/Quitter.ico", stage / "resources/Quitter.ico")
        (stage / "ThirdPartyNotices.txt").write_text(
            notices(metadata, version), encoding="utf8"
        )
        package = f"Quitter-{version}.msi"
        run(
            wix,
            "build",
            "Quitter.wxs",
            "-arch",
            "x64",
            "-d",
            "Version=" + version.split("-")[0],
            "-out",
            package,
            "-pdbtype",
            "none",
            cwd=stage,
        )
        run(
            wix,
            "msi",
            "decompile",
            package,
            "-x",
            "extracted",
            "-o",
            "check.wxs",
            cwd=stage,
        )
        payload = [p for p in (stage / "extracted").rglob("*") if p.is_file()]
        for name in ("Quitter.exe", "ThirdPartyNotices.txt"):
            data = (stage / name).read_bytes()
            if not any(p.read_bytes() == data for p in payload):
                raise ValueError("MSI verification failed: " + name)
        check = (stage / "check.wxs").read_text("utf-8-sig")
        if (
            "3ABF9B08-7743-4953-BA17-1D6551781888" not in check.upper()
            or check.count("<File ") != 2
        ):
            raise ValueError("Unexpected MSI upgrade code or payload")
        os.replace(stage / package, output / package)
        print(package, hashlib.sha256((output / package).read_bytes()).hexdigest())


if __name__ == "__main__":
    main()
