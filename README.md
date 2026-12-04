# Shrink

Shrink converts videos into web-ready MP4 files on your computer. Drop one or more videos into the window or click to browse. Each result is saved beside its source as `name-shrink.mp4`. You can also choose an output folder. Existing files are preserved.

**[Download Shrink for Windows, macOS or Linux](https://github.com/Norin-Media/Shrink/releases/latest)**

| Platform | Package |
| --- | --- |
| Windows x64 | Setup executable |
| macOS 14 or later, Apple Silicon | Disk image |
| Linux x86-64 | Debian or RPM package |

The flag switches between English, Svenska and Deutsch. English is the default. Shrink remembers your language and output folder on the device.

## Video and privacy

Shrink uses a single H.264 preset with MP4 fast start, 30 fps and AAC for videos with audio. The output keeps its aspect ratio and fits within 1920 × 1080 or 1080 × 1920. File size depends on the footage. FFmpeg and FFprobe are bundled, and video processing works offline. The installer includes the FFmpeg distribution's notices and source information.

## Build from source

Install Rust stable, Node.js 22.12 or newer, Python 3.9 or newer, and the [Tauri platform prerequisites](https://v2.tauri.app/start/prerequisites/). Run these commands from the project directory.

```sh
npm ci
python tools/prepare_ffmpeg.py
npm run tauri -- build --ci -- --locked
```

The build script verifies the pinned FFmpeg package against its SHA-256 digest. The GitHub Actions workflow verifies the installers using generated videos with and without sound.
