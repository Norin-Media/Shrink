#!/usr/bin/env bash
# Run with a full development FFmpeg. Extra encoders are used only for fixtures.
set -euo pipefail
mkdir -p "${1:?Pass the output directory}"
cd "$1"
clip() {
  local size=$1
  shift
  ffmpeg -nostdin -v error -y -f lavfi -i "testsrc2=size=$size:rate=30:duration=1" "$@"
}
audio=(-f lavfi -i 'sine=frequency=440:duration=1')
clip 100x180 "${audio[@]}" -c:v mpeg4 -c:a aac audio.mov
clip 100x180 -c:v mpeg4 silent.mov
for size in 2048x1152 1152x2048; do
  clip "$size" -frames:v 8 -c:v mpeg4 "scene-$size.mp4"
done
mkdir -p formats
clip 320x180 "${audio[@]}" -c:v libx264 -c:a aac formats/camera.mp4
clip 320x180 -c:v libx265 -threads 2 -x265-params 'pools=2:log-level=error' -tag:v hvc1 phone.mov
ffmpeg -nostdin -v error -y -display_rotation:v:0 90 -i phone.mov -c copy formats/phone.mov
rotation=$(ffprobe -v error -select_streams v:0 -show_entries stream_side_data=rotation -of default=nw=1:nk=1 formats/phone.mov)
[[ "$rotation" == 90 ]]
clip 320x180 "${audio[@]}" -c:v prores_ks -threads 2 -c:a pcm_s24le formats/studio.mov
clip 320x180 "${audio[@]}" -c:v libvpx-vp9 -threads 2 -c:a libopus formats/browser.webm
clip 320x180 -c:v libaom-av1 -cpu-used 8 -threads 2 formats/av1.mkv
clip 320x180 "${audio[@]}" -c:v mpeg4 -c:a libmp3lame formats/archive.avi
clip 320x180 "${audio[@]}" -c:v mpeg2video -c:a mp2 formats/broadcast.mpg
clip 320x180 "${audio[@]}" -c:v mpeg2video -c:a ac3 -f mpegts formats/camcorder.mts
clip 320x180 "${audio[@]}" -c:v wmv2 -c:a wmav2 formats/windows.wmv
clip 176x144 "${audio[@]}" -c:v h263 -c:a aac formats/mobile.3gp
clip 720x576 "${audio[@]}" -r 25 -c:v mpeg2video -ar 48000 -c:a pcm_s16le formats/edit.mxf
clip 320x180 "${audio[@]}" -c:v libtheora -c:a libvorbis formats/ogg.ogv
