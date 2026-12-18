#!/usr/bin/env python3
"""Install the desktop entry and the hicolor icon set for the current user.

usage: scripts/install-linux-desktop.py [--exec PATH]

Copies crates/antimatter-app/assets/linux/icons/hicolor/* into
$XDG_DATA_HOME/icons (default ~/.local/share/icons) and writes antimatter.desktop into
$XDG_DATA_HOME/applications, with Exec pointing at PATH (default: the antimatter binary
found on PATH; a relative PATH is resolved to an absolute one). Refreshes the desktop
database and the icon cache when those tools are installed.
"""
import argparse
import os
import pathlib
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
ASSETS = ROOT / "crates/antimatter-app/assets/linux"


def data_home() -> pathlib.Path:
    env = os.environ.get("XDG_DATA_HOME")
    if env and os.path.isabs(env):
        return pathlib.Path(env)
    return pathlib.Path(os.environ.get("HOME", "")) / ".local/share"


def resolve_exec(given: str | None) -> str | None:
    if given is None:
        return shutil.which("antimatter")
    path = pathlib.Path(given).expanduser()
    if path.parent == pathlib.Path(".") and not path.exists():
        return shutil.which(given) or given
    return str(path.resolve()) if path.exists() else shutil.which(given) or str(path)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exec", dest="exec_path", help="the antimatter binary the entry launches")
    args = parser.parse_args()

    icons_src = ASSETS / "icons/hicolor"
    icons_dst = data_home() / "icons/hicolor"
    for size_dir in sorted(icons_src.iterdir()):
        dst = icons_dst / size_dir.name / "apps"
        dst.mkdir(parents=True, exist_ok=True)
        for png in size_dir.glob("apps/*.png"):
            shutil.copy2(png, dst / png.name)
            print(f"installed {dst / png.name}")

    entry = (ASSETS / "antimatter.desktop").read_text(encoding="utf-8")
    exec_path = resolve_exec(args.exec_path)
    if exec_path:
        lines = [
            f"Exec={exec_path} %U" if line.startswith("Exec=") else line
            for line in entry.splitlines()
        ]
        entry = "\n".join(lines) + "\n"
    else:
        print("antimatter not found on PATH: keeping Exec=antimatter in the desktop entry",
              file=sys.stderr)
    apps = data_home() / "applications"
    apps.mkdir(parents=True, exist_ok=True)
    desktop = apps / "antimatter.desktop"
    desktop.write_text(entry, encoding="utf-8")
    print(f"installed {desktop}")

    for cmd in (["update-desktop-database", str(apps)],
                ["gtk-update-icon-cache", "-f", "-t", str(icons_dst)]):
        if shutil.which(cmd[0]):
            subprocess.run(cmd, check=False)
    return 0


if __name__ == "__main__":
    sys.exit(main())
