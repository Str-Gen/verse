"""Build Verse, link this checkout, or install a standalone Linux desktop copy."""
import argparse
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
APP_ID = "io.github.StrGen.Verse"
MIME = "application/epub+zip"


def copy(source, destination):
    destination.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=destination.parent) as temp:
        stage = Path(temp) / destination.name
        shutil.copy2(source, stage)
        stage.replace(destination)


def desktop_entry(binary):
    # Exec has its own quoting rules, applied after desktop-entry string escapes.
    path = str(binary)
    if any(c in path for c in "\n\r"):
        raise ValueError("A desktop command path cannot contain a newline")
    quoted = "".join("\\" + c if c in '\\"$' + chr(96) else c for c in path)
    escaped = quoted.replace("\\", "\\\\").replace("%", "%%")
    return f"""[Desktop Entry]
Type=Application
Name=Verse
GenericName=EPUB Reader
Comment=Read books page by page or one word at a time
Exec="{escaped}" %f
Icon={APP_ID}
Terminal=false
Categories=Office;Viewer;
MimeType={MIME};
StartupWMClass={APP_ID}
Keywords=books;ebooks;reading;speed;
"""


def install(binary, bin_dir, data, desktop=False, default=False):
    command = bin_dir / "verse"
    destination = data / "verse"
    legacy = ROOT / "scripts/.local/commands"
    ours = {legacy / "verse", destination / "verse", ROOT / "target/debug/verse",
            ROOT / "target/release/verse"}
    if os.path.lexists(command) and not (command.is_symlink() and command.resolve() in ours):
        raise ValueError(f"Refusing to overwrite an unrelated command at {command}")
    if desktop:
        if sys.platform != "linux":
            raise ValueError("Desktop registration requires Linux")
        copy(binary, destination / "verse")
        binary = destination / "verse"
        for name in ("worker.py", "vocabulary.py", "dictionary.py"):
            copy(ROOT / "crates/reader-core/vocabulary" / name, destination / "vocabulary" / name)
        for file in (ROOT / "assets/dictionary").iterdir():
            if file.is_file():
                copy(file, destination / "dictionary" / file.name)
        copy(ROOT / "assets/fonts/OFL.txt", destination / "fonts/OFL.txt")
        copy(ROOT / "LICENSE", destination / "LICENSE")
        copy(ROOT / "assets/verse.svg", data / f"icons/hicolor/scalable/apps/{APP_ID}.svg")
        apps = data / "applications"
        apps.mkdir(parents=True, exist_ok=True)
        entry = apps / f"{APP_ID}.desktop"
        with tempfile.TemporaryDirectory(dir=apps) as tmp:
            stage = Path(tmp) / entry.name
            stage.write_text(desktop_entry(binary))
            if shutil.which("desktop-file-validate"):
                subprocess.run(["desktop-file-validate", stage], check=True)
            stage.replace(entry)
        if shutil.which("update-desktop-database"):
            subprocess.run(["update-desktop-database", apps], check=True)
    bin_dir.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=bin_dir) as tmp:
        link = Path(tmp) / "verse"
        link.symlink_to(binary)
        link.replace(command)
    for name in ("verse-qt", "verse-tauri"):
        link = bin_dir / name
        if link.is_symlink() and link.resolve() == legacy / name:
            link.unlink()
    if default:
        subprocess.run(["xdg-mime", "default", entry.name, MIME], check=True)
        result = subprocess.check_output(["xdg-mime", "query", "default", MIME], text=True)
        if result.strip() != entry.name:
            raise RuntimeError(f"EPUB association still resolves to {result.strip()}")
    print(f"{command} → {binary}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--debug", action="store_true")
    parser.add_argument("--bin-dir", type=Path, default=Path.home() / ".local/bin")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--no-link", action="store_true", help="build only")
    mode.add_argument("--install", action="store_true", help="install the Linux app and desktop entry")
    mode.add_argument("--default-epub", action="store_true", help="install on Linux and open EPUBs with Verse")
    args = parser.parse_args()
    profile = "debug" if args.debug else "release"
    command = ["cargo", "build", "--locked", "-p", "verse"]
    if not args.debug:
        command.append("--release")
    subprocess.run(command, cwd=ROOT, check=True)
    if not args.no_link:
        data = Path(os.environ.get("XDG_DATA_HOME") or Path.home() / ".local/share")
        binary = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")) / profile / "verse"
        install(binary.absolute(), args.bin_dir.absolute(), data.absolute(),
                args.install or args.default_epub, args.default_epub)


if __name__ == "__main__":
    main()
