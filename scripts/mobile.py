#!/usr/bin/env python3
"""Use the exact Rune SDK pinned in Cargo.lock, without modifying its checkout."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("platform", choices=("android", "ios"))
    parser.add_argument("--abi", choices=("arm64-v8a", "x86_64"), default="arm64-v8a")
    parser.add_argument("--device", action="store_true", help="target iPhone rather than Simulator")
    args = parser.parse_args()
    os.chdir(ROOT)
    data = json.loads(subprocess.check_output(["cargo", "metadata", "--locked", "--format-version", "1"]))
    target = Path(data["target_directory"])
    sdk = next(Path(pkg["manifest_path"]).parents[2] for pkg in data["packages"] if pkg["name"] == "rune")
    if args.platform == "ios":
        subprocess.run([sdk / "scripts/ios-app", "--manifest-path", ROOT / "Cargo.toml",
                        "--package", "verse", "--name", "Verse", "--bin", "verse",
                        "--bundle-id", "io.github.strgen.verse", "--out", target / "ios",
                        "--target", "device" if args.device else "sim", "--release"], check=True)
        return
    # Rune's no-Gradle Android packager expects the app and SDK in one workspace.
    # Give it a temporary view of both and keep build products in our target.
    target.mkdir(exist_ok=True, parents=True)
    with tempfile.TemporaryDirectory(dir=target) as tmp:
        root = Path(tmp)
        for directory in ("crates", "scripts"):
            (root / directory).mkdir()
        for name in ("Cargo.toml", "Cargo.lock", "apps", "assets", "crates/reader-cli",
                     "crates/reader-core", "target"):
            (root / name).symlink_to(target if name == "target" else ROOT / name)
        (root / "crates/rune").symlink_to(sdk / "crates/rune")
        for script in ("android-run.sh", "check_android_so.py"):
            shutil.copy2(sdk / "scripts" / script, root / "scripts" / script)
        subprocess.run(["bash", root / "scripts/android-run.sh", "--build-only",
                        "--release", "--abi", args.abi, "apps/android"],
                       env={**os.environ, "CARGO_TARGET_DIR": str(target)}, check=True)


if __name__ == "__main__":
    main()
