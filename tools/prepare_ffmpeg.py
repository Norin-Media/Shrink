"""Prepare the bundled media programs for a local Shrink build."""
from pathlib import Path
import platform
import subprocess


def main():
    root = Path(__file__).resolve().parents[1]
    machine = platform.machine().lower()
    if platform.system() == "Windows" and machine in ("amd64", "x86_64"):
        command = ["wsl.exe", "--cd", str(root), "--", "bash", "tools/build_ffmpeg.sh", "windows-x64"]
    else:
        target = {
            ("Linux", "x86_64"): "linux-x64",
            ("Darwin", "arm64"): "macos-arm64",
            ("Darwin", "x86_64"): "macos-x64",
        }.get((platform.system(), machine))
        if not target:
            raise SystemExit(f"Unsupported build host: {platform.system()} {machine}")
        command = ["bash", "tools/build_ffmpeg.sh", target]
    subprocess.run(command, cwd=root, check=True)


if __name__ == "__main__":
    main()
