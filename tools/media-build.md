# Shrink media tools

Shrink ships FFmpeg and FFprobe as standalone programs built with FFmpeg, x264, dav1d and zlib. The installer includes the upstream license texts and source revisions. The exact source trees and build script are available in [the media source archive](https://github.com/Norin-Media/Shrink/releases/download/v1.0.2/Shrink-1.0.2-media-sources.tar.gz).

Build on x86-64 Linux for Linux and Windows, or on Apple Silicon for macOS. Install a C compiler, Git, Make, pkg-config, Meson, Ninja and NASM. For Windows, install the x86-64 MinGW-w64 GCC toolchain on the Linux build host. The macOS deployment target is 14.0.

Run `bash tools/build_ffmpeg.sh linux-x64`, `bash tools/build_ffmpeg.sh windows-x64` or `bash tools/build_ffmpeg.sh macos-arm64`. Binaries go in `src-tauri/binaries` and notices in `src-tauri/notices`. To stage them in a different directory, set `SHRINK_MEDIA_OUTPUT`. Building from the unpacked media source archive uses its local sources. Building from the application repository fetches the pinned revisions.
