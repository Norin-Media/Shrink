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

The build compiles FFmpeg, x264, dav1d and zlib from pinned source revisions. The bundled tools read formats including MP4, MOV, MKV, WebM, AVI, MPEG-TS, WMV, MXF, 3GP and Ogg video. Both profiles write H.264 video with AAC when the input has audio. Each platform's package is tested with generated camera, editing and web formats. The [corresponding media sources](https://github.com/Norin-Media/Shrink/releases/download/v1.0.3/Shrink-1.0.3-media-sources.tar.gz) are included with the release.

## Local API and MCP

Open **API/MCP** next to the language flag and choose a workspace folder. For an AI client, select **Copy MCP configuration**, paste it into the client's MCP server settings and reconnect. Clients with a form can use the generated command and arguments directly. The client launches Shrink over standard input/output and can work with the desktop window closed.

The tools are `shrink_compress`, `shrink_job_status` and `shrink_cancel_job`. Pass `input` and optionally `output_dir`. Both paths must resolve inside the workspace. Relative paths start at its root. The destination defaults to the input folder and existing files are preserved.
Shrink accepts `quality` as `balanced` (default) or `low`. Automation reads self-contained media files, including MP4, MOV, MKV, WebM, AVI, WMV, MXF and MPEG transport streams.

For a script, expand **Local HTTP API** in the dialog, start it and copy the address and access key. Each session has its own key and listens on IPv4 loopback. Set `API_URL` and `API_KEY` to those values. For example, in a POSIX shell:

```sh
curl -X POST "$API_URL/v1/compressions" -H "Authorization: Bearer $API_KEY" \
  -H 'Content-Type: application/json' -d '{"input":"film.mov"}'
curl "$API_URL/v1/jobs/$JOB_ID" -H "Authorization: Bearer $API_KEY"
```

Use the returned `id` as `JOB_ID`. A completed job includes the saved path and file size. To cancel a job, send `DELETE /v1/jobs/{id}`. Each server processes one job at a time and retains the latest 64 statuses in memory. A busy HTTP server returns 409. Stop the API in the dialog or close the app to end the session.

For headless HTTP, launch the installed executable with `--api --root FOLDER` and optionally `--port PORT`. Read the first stdout line for the JSON address and token. Keep stdin open for the lifetime of the server. For MCP, use `--mcp --root FOLDER`.

## License

You may use the original Shrink application code under either the [MIT License](LICENSE-MIT) or the [Apache License, Version 2.0](LICENSE-APACHE), at your choice (`MIT OR Apache-2.0`).

Shrink bundles FFmpeg and FFprobe with x264 under GPL-2.0-or-later. The third-party notices list the bundled media components, their licenses and the corresponding source archive. [Third-party notices](THIRD-PARTY-NOTICES.md).
