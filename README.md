# Shrink

Shrink by [Norin Media](https://norin.media/) converts videos into web-ready MP4 files on your computer. Drop one or more videos into the window or click to browse. Each result is saved beside its source as `name-shrink.mp4`. You can also choose an output folder. Existing files are preserved.

**[Download Shrink for Windows, macOS or Linux](https://github.com/Norin-Media/Shrink/releases/latest)**

![Shrink in English with the video drop area and Balanced quality selected](docs/screenshot.png)

| Platform | Package |
| --- | --- |
| Windows x64 | Setup executable |
| macOS 14 or later, Apple Silicon | Disk image |
| Linux x86-64 | Debian or RPM package |

The flag switches between English, Svenska and Deutsch. English is the default. Shrink remembers your language, quality and output folder on the device.

## Video and privacy

Balanced (default) fits videos within 1920 × 1080 in landscape or 1080 × 1920 in portrait, using H.264 at CRF 25. Low fits within 1280 × 720 or 720 × 1280 and uses CRF 28 for stronger compression. Both preserve the aspect ratio, keep smaller videos at their original size and use MP4 fast start, 30 fps and AAC for videos with audio. File size depends on the footage. FFmpeg and FFprobe are bundled, and video processing works offline. The installer includes the FFmpeg distribution's notices and source information.

## Build from source

Install Rust stable, Node.js 22.12 or newer, Python 3.9 or newer, the [Tauri platform prerequisites](https://v2.tauri.app/start/prerequisites/) and the [media build tools](tools/media-build.md). Windows developers build the two media programs in WSL with MinGW-w64. Run these commands from the project directory.

```sh
npm ci
python tools/prepare_ffmpeg.py
npm run tauri -- build --ci -- --locked
```

The build compiles FFmpeg, x264, dav1d and zlib from pinned source revisions. The bundled tools read formats including MP4, MOV, MKV, WebM, AVI, MPEG-TS, WMV, MXF, 3GP and Ogg video. Both profiles write H.264 video with AAC when the input has audio. Each platform's package is tested with generated camera, editing and web formats. The [corresponding media sources](https://github.com/Norin-Media/Shrink/releases/download/v1.0.2/Shrink-1.0.2-media-sources.tar.gz) are included with the release.
