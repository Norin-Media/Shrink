# Third-party notices for Shrink

Norin Media licenses the original Shrink application code under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your choice. The installer also distributes third-party software under its own terms.

## FFmpeg, FFprobe and x264

Shrink starts FFmpeg and FFprobe as separate local executables. Both are built with `--enable-gpl` and link the x264 library for H.264 support. The bundled executables and x264 are licensed under the GNU General Public License, version 2 or any later version (`GPL-2.0-or-later`). [FFmpeg licensing](https://ffmpeg.org/legal.html) · [GNU GPL version 2](https://www.gnu.org/licenses/old-licenses/gpl-2.0.html).

When redistributing these binaries, include their copyright and license notices and provide the corresponding source as required by the GPL. Each release provides a matching media source archive alongside the installers. It contains the exact source revisions and build script for the distributed media tools. [Shrink 1.0.3 media sources](https://github.com/Norin-Media/Shrink/releases/download/v1.0.3/Shrink-1.0.3-media-sources.tar.gz) · [Build instructions](https://github.com/Norin-Media/Shrink/blob/v1.0.3/tools/media-build.md).

## Other components

The media tools include the dav1d AV1 decoder under the BSD 2-Clause License and zlib under the zlib License. The installer’s `notices/` directory includes the upstream license texts, copyright notices and source revisions. The corresponding source archive includes both libraries.

Shrink uses the Tauri application framework under MIT or Apache-2.0. [Tauri licenses](https://github.com/tauri-apps/tauri#licenses).
