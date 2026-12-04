"""Prepare self-contained FFmpeg sidecars and their upstream notices for Tauri."""
import hashlib
import os
from pathlib import Path
import platform
import shutil
import subprocess
import tarfile
import tempfile
import urllib.request
import zipfile

ROOT = Path(__file__).resolve().parents[1]
# portable-ffmpeg-full 0.5.0, packaged FFmpeg 9.0.2. No Python runs in Shrink.
WHEELS = {
    "x86_64-pc-windows-msvc": ("windows", "win_amd64", "fa/30/f905280d9de37b5bf8d89dced7721b41685d5b7a137d7ea862d0483493dd", "cfeb70fbde4582cef12b930ba5fa6cba10657c3bf23a1b36f0baeee089fc0c64"),
    "x86_64-unknown-linux-gnu": ("linux", "manylinux_2_28_x86_64", "83/a6/791a4c00de84ecfe09c1361894d766750948c098551535c70c430ed7f188", "8c5372652d49153687dd3276d8750527cf10dc5088c17122ab755db96c1c728a"),
    "aarch64-apple-darwin": ("mac-arm", "macosx_12_0_arm64", "07/19/473fcb9720e08de2f18b3a4d4d50d4b048ff0d00fed978f7c1b30def70e0", "c146f8c37e25f964c1333a65e27c42068e2b33b727a0ad67df8b7f523329e3b6"),
    "x86_64-apple-darwin": ("mac-intel", "macosx_12_0_x86_64", "02/92/c30de4e25eb917575ba85adbe3ca2245d5813a76d93156b8f68046668724", "ee690f9165fe20e7ddea36c0c7f7697494c8f62d36419f7eaf3a6243b07d9485"),
}


def prepare():
    triple = next(line.split(": ")[1] for line in subprocess.check_output(
        ["rustc", "-vV"], text=True).splitlines() if line.startswith("host: "))
    cache_name, tag, path, checksum = WHEELS[triple]
    cache = ROOT / ".cache"
    cache.mkdir(exist_ok=True)
    wheel = cache / (cache_name + ".whl")
    if not wheel.exists():
        url = f"https://files.pythonhosted.org/packages/{path}/portable_ffmpeg_full-0.5.0-py3-none-{tag}.whl"
        with tempfile.NamedTemporaryFile(dir=cache, delete=False) as part:
            try:
                with urllib.request.urlopen(url, timeout=90) as response:
                    shutil.copyfileobj(response, part)
            except BaseException:
                part.close()
                Path(part.name).unlink(missing_ok=True)
                raise
        os.replace(part.name, wheel)
    digest = hashlib.sha256()
    with wheel.open("rb") as data:
        for chunk in iter(lambda: data.read(1024 * 1024), b""):
            digest.update(chunk)
    if digest.hexdigest() != checksum:
        wheel.unlink()
        raise ValueError("FFmpeg wheel checksum mismatch")
    suffix = ".exe" if platform.system() == "Windows" else ""
    binaries = ROOT / "src-tauri/binaries"
    notices = ROOT / "src-tauri/notices"
    binaries.mkdir(exist_ok=True)
    notices.mkdir(exist_ok=True)
    files = {name + suffix: binaries / f"shrink-{name}-{triple}{suffix}" for name in ("ffmpeg", "ffprobe")}
    for name in ("FFmpeg-GPL-3.0.txt", "THIRD_PARTY_NOTICES.txt", "SOURCE.txt", "PROVENANCE.json"):
        files[name] = notices / name
    with zipfile.ZipFile(wheel) as package, package.open("portable_ffmpeg_full/ffmpeg.tar.xz") as compressed:
        with tarfile.open(fileobj=compressed, mode="r|xz") as archive:
            for member in archive:
                name = Path(member.name).name
                if name not in files or not member.isfile():
                    continue
                dest = files.pop(name)
                with archive.extractfile(member) as src, dest.open("wb") as out:
                    shutil.copyfileobj(src, out)
                dest.chmod(0o755 if dest.parent == binaries else 0o644)
    if files:
        raise ValueError(f"Missing FFmpeg package entries: {list(files)}")
    print(f"Prepared FFmpeg and FFprobe for {triple}")


if __name__ == "__main__":
    prepare()
