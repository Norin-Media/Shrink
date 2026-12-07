#!/usr/bin/env bash
# Build on Linux for Linux/Windows x64, or on Apple Silicon for macOS arm64.
set -eo pipefail
target=${1:?Pass linux-x64, windows-x64, or macos-arm64}
root=$(cd "$(dirname "$0")/.." && pwd)
output=${SHRINK_MEDIA_OUTPUT:-"$root/src-tauri"}
mkdir -p "$output"
output=$(cd "$output" && pwd)
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
cd "$scratch"
prefix="$scratch/prefix"
mkdir -p "$prefix/include" "$prefix/lib" "$scratch/licenses"
jobs=${SHRINK_BUILD_JOBS:-$(getconf _NPROCESSORS_ONLN)}

# The source archive is also usable offline by placing this script in tools/
# next to its supplied sources/ directory.
fetch() {
  local name=$1 url=$2 commit=$3
  if [[ -d "$root/sources/$name" ]]; then
    cp -R "$root/sources/$name" "$name"
  else
    git init -q "$name"
    git -C "$name" fetch -q --depth=1 "$url" "$commit"
    test "$(git -C "$name" rev-parse FETCH_HEAD)" = "$commit"
    git -C "$name" checkout -q --detach FETCH_HEAD
  fi
  printf '%s %s %s\n' "$name" "$url" "$commit" >> "$scratch/licenses/REVISIONS.txt"
}
fetch ffmpeg https://github.com/FFmpeg/FFmpeg.git 76c070aa057b590b75343e848f8b98b03c496572
fetch x264 https://github.com/mirror/x264.git 31e19f92f00c7003fa115047ce50978bc98c3a0d
fetch dav1d https://github.com/videolan/dav1d.git 6c7bee685677fd997a431302be4fea8ea4017606
fetch zlib https://github.com/madler/zlib.git da607da739fa6047df13e66a2af6b8bec7c2a498

if [[ -n ${SHRINK_MEDIA_SOURCE_ARCHIVE:-} ]]; then
  mkdir -p source-kit/{sources,tools}
  for name in ffmpeg x264 dav1d zlib; do
    mkdir "source-kit/sources/$name"
    (cd "$name" && tar --exclude=.git -cf - .) | tar -xf - -C "source-kit/sources/$name"
  done
  cp "$root/tools/build_ffmpeg.sh" source-kit/tools/
  cp "$scratch/licenses/REVISIONS.txt" source-kit/
  cp "$root/tools/media-build.md" source-kit/README.md
  cp "$root/tools/media-build.md" source-kit/tools/
  tar -czf "$SHRINK_MEDIA_SOURCE_ARCHIVE" -C source-kit .
fi

ff_target=() x264_target=() meson_target=()
suffix=''
case "$target" in
  linux-x64)
    [[ $(uname -sm) = 'Linux x86_64' ]]
    triple=x86_64-unknown-linux-gnu ;;
  macos-arm64)
    [[ $(uname -sm) = 'Darwin arm64' ]]
    export MACOSX_DEPLOYMENT_TARGET=14.0
    triple=aarch64-apple-darwin ;;
  macos-x64)
    [[ $(uname -sm) = 'Darwin x86_64' ]]
    export MACOSX_DEPLOYMENT_TARGET=14.0
    triple=x86_64-apple-darwin ;;
  windows-x64)
    [[ $(uname -s) = Linux ]]
    cross=x86_64-w64-mingw32
    suffix=.exe
    triple=x86_64-pc-windows-msvc
    ff_target=(--enable-cross-compile --target-os=mingw32 --arch=x86_64 "--cross-prefix=$cross-" --extra-ldflags=-static)
    x264_target=("--host=$cross" "--cross-prefix=$cross-")
    cat > windows.ini <<'EOF'
[binaries]
c = 'x86_64-w64-mingw32-gcc'
ar = 'x86_64-w64-mingw32-ar'
strip = 'x86_64-w64-mingw32-strip'
windres = 'x86_64-w64-mingw32-windres'
[host_machine]
system = 'windows'
cpu_family = 'x86_64'
cpu = 'x86_64'
endian = 'little'
EOF
    meson_target=(--cross-file "$scratch/windows.ini") ;;
  *) echo "Unsupported target: $target" >&2; exit 2 ;;
esac
export PKG_CONFIG_LIBDIR="$prefix/lib/pkgconfig"
unset PKG_CONFIG_PATH
if [[ "$target" = windows-x64 ]]; then
  (cd zlib && make -j"$jobs" -f win32/Makefile.gcc PREFIX="$cross-" libz.a)
  cp zlib/libz.a "$prefix/lib/"
  cp zlib/zlib.h zlib/zconf.h "$prefix/include/"
else
  (cd zlib && ./configure --static --prefix="$prefix" && make -j"$jobs" && make install)
fi
(cd x264 && ./configure --prefix="$prefix" --enable-static --enable-pic --disable-cli --disable-opencl "${x264_target[@]}" && make -j"$jobs" && make install)
meson setup davbuild dav1d --prefix="$prefix" --libdir=lib --buildtype=release --default-library=static \
  -Denable_tools=false -Denable_examples=false -Denable_tests=false "${meson_target[@]}"
ninja -j"$jobs" -C davbuild install

# Keep the native demuxers, parsers and decoders. Restrict output, filters and
# protocols to Shrink's export, progress reporting and full output decode check.
(cd ffmpeg && ./configure --prefix="$prefix" --disable-autodetect --disable-doc --disable-debug \
  --disable-shared --enable-static --disable-avdevice --disable-network --disable-hwaccels \
  --disable-programs --enable-ffmpeg --enable-ffprobe --enable-gpl --enable-libx264 --enable-libdav1d --enable-zlib \
  --pkg-config=pkg-config --pkg-config-flags=--static --extra-cflags="-I$prefix/include" --extra-ldflags="-L$prefix/lib" \
  --disable-encoders --enable-encoder=libx264,aac,wrapped_avframe,pcm_s16le \
  --disable-muxers --enable-muxer=mp4,null --disable-protocols --enable-protocol=file,pipe \
  --disable-filters --enable-filter=scale,fps,format,aformat,aresample,transpose,hflip,vflip,rotate,trim,atrim,null,anull \
  "${ff_target[@]}" && make -j"$jobs" "ffmpeg$suffix" "ffprobe$suffix")

cp ffmpeg/COPYING.* ffmpeg/LICENSE.md "$scratch/licenses/"
cp x264/COPYING "$scratch/licenses/x264-COPYING.txt"
cp dav1d/COPYING "$scratch/licenses/dav1d-COPYING.txt"
cp zlib/LICENSE "$scratch/licenses/zlib-LICENSE.txt"
cp "$root/tools/media-build.md" "$scratch/licenses/SOURCE.txt"
mkdir -p "$output/binaries" "$output/notices"
for tool in ffmpeg ffprobe; do
  install -m 755 "ffmpeg/$tool$suffix" "$output/binaries/shrink-$tool-$triple$suffix"
done
# Also remove obsolete notices from upgrades of a development checkout.
for old in FFmpeg-GPL-3.0.txt THIRD_PARTY_NOTICES.txt PROVENANCE.json; do
  rm -f "$output/notices/$old"
done
cp "$scratch/licenses/"* "$output/notices/"
