# Third-party notices — Shrink

Shrink by Norin Media is licensed under the Apache License 2.0 (see LICENSE). The installers
bundle separate media programs whose licenses differ from Shrink's own.

## FFmpeg and FFprobe

The bundled FFmpeg and FFprobe are built from pinned FFmpeg sources with `--enable-gpl` and
x264 support, so those binaries are distributed under the GNU General Public License,
version 3. FFmpeg is Copyright (c) 2000-2026 the FFmpeg developers, https://ffmpeg.org/.

- License: GNU GPL v3 — https://www.gnu.org/licenses/gpl-3.0.html
- Corresponding source: the `Shrink-<version>-media-sources.tar.gz` asset attached to each
  GitHub release, plus the build recipe in `tools/build_ffmpeg.sh` and `tools/media-build.md`.
- FFmpeg's own license and configuration details: https://ffmpeg.org/legal.html

## x264

The bundled x264 is licensed under the GNU GPL, version 2. Copyright (c) 2003-2026 x264
project contributors, https://www.videolan.org/developers/x264.html. Source is included in the
media sources archive described above.

## dav1d

The bundled dav1d decoder is licensed under the BSD 2-Clause License. Copyright (c) 2018-2026,
VideoLAN and dav1d authors, https://code.videolan.org/videolan/dav1d.

## zlib

The bundled zlib is licensed under the zlib License. Copyright (c) 1995-2026 Jean-loup Gailly
and Mark Adler, https://zlib.net/.

## Application framework

Shrink is built with Tauri, licensed under MIT or Apache-2.0, https://tauri.app/.
