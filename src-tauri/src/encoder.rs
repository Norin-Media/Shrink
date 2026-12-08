use serde::{Deserialize, Serialize};
use std::ffi::OsStr;
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tempfile::Builder;

pub struct Tools {
    pub ffmpeg: PathBuf,
    pub ffprobe: PathBuf,
    standalone_inputs: bool,
}

impl Tools {
    pub fn for_automation(exe: &Path) -> Result<Self,String> {
        let mut tools = Self::beside(exe)?;
        tools.standalone_inputs = true;
        Ok(tools)
    }

    // Limit automated callers to self-contained media containers. Playlists
    // and scripts can otherwise refer to additional files outside the workspace.
    fn input_options(&self, command: &mut Command) {
        if self.standalone_inputs {
            command.args(["-format_whitelist", "mov,matroska,webm,avi,mpeg,mpegts,asf,mxf,ogg,flv,h264,hevc,av1,ivf"]);
        }
    }

    pub fn beside(exe: &Path) -> Result<Self, String> {
        let dir = exe.parent().ok_or("tools")?;
        let tool = |name| dir.join(format!("shrink-{name}{}", std::env::consts::EXE_SUFFIX));
        let result = Self {
            ffmpeg: tool("ffmpeg"),
            ffprobe: tool("ffprobe"),
            standalone_inputs: false,
        };
        if result.ffmpeg.is_file() && result.ffprobe.is_file() {
            Ok(result)
        } else {
            Err("tools".into())
        }
    }
}

fn command(path: &Path) -> Command {
    let mut cmd = Command::new(path);
    cmd.stdin(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    cmd
}

#[derive(Serialize, Clone)]
pub struct Progress {
    pub stage: &'static str,
    pub percent: Option<u8>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Encoded {
    pub path: PathBuf,
    pub input_bytes: u64,
    pub output_bytes: u64,
}

#[derive(Deserialize)]
struct Disposition {
    attached_pic: u8,
}

#[derive(Deserialize)]
struct Stream {
    index: u32,
    codec_type: String,
    codec_name: Option<String>,
    pix_fmt: Option<String>,
    disposition: Disposition,
    avg_frame_rate: Option<String>,
}

#[derive(Deserialize)]
struct Format {
    format_name: String,
    duration: Option<String>,
}

#[derive(Deserialize)]
struct Media {
    streams: Vec<Stream>,
    format: Format,
}

impl Media {
    fn video(&self) -> Option<&Stream> {
        self.streams
            .iter()
            .find(|s| s.codec_type == "video" && s.disposition.attached_pic == 0)
    }
    fn audio(&self) -> Option<&Stream> {
        self.streams.iter().find(|s| s.codec_type == "audio")
    }
    fn seconds(&self) -> Option<f64> {
        self.format
            .duration
            .as_ref()?
            .parse::<f64>()
            .ok()
            .filter(|n| n.is_finite() && *n > 0.0)
    }
}

fn probe(tools: &Tools, path: &Path) -> Result<Media, String> {
    let mut cmd = command(&tools.ffprobe);
    tools.input_options(&mut cmd);
    let out = cmd.args(["-v", "error", "-protocol_whitelist", "file,pipe",
        "-show_entries", "format=format_name,duration:stream=index,codec_type,codec_name,pix_fmt,avg_frame_rate:stream_disposition=attached_pic",
        "-of", "json", "-i"]).arg(path).output().map_err(|e| format!("tools\n{e}"))?;
    if !out.status.success() {
        return Err(format!(
            "input\n{}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    serde_json::from_slice(&out.stdout).map_err(|e| format!("input\n{e}"))
}

// FFmpeg emits machine-readable progress on stdout. Keep draining it while the
// worker watches the child, including when the customer closes the window.
fn run(
    mut cmd: Command,
    closing: &AtomicBool,
    code: &str,
    mut line: impl FnMut(&str) + Send,
) -> Result<(), String> {
    if closing.load(Ordering::Acquire) {
        return Err("cancelled".into());
    }
    let mut log = tempfile::tempfile().map_err(|e| format!("save\n{e}"))?;
    let log_writer = log.try_clone().map_err(|e| format!("save\n{e}"))?;
    let mut child = cmd
        .stdout(Stdio::piped())
        .stderr(log_writer)
        .spawn()
        .map_err(|e| format!("tools\n{e}"))?;
    let stdout = child.stdout.take().expect("piped stdout");
    let status = std::thread::scope(|scope| {
        scope.spawn(move || {
            for message in BufReader::new(stdout).lines().map_while(Result::ok) {
                line(&message);
            }
        });
        loop {
            if closing.load(Ordering::Acquire) {
                let _ = child.kill();
            }
            match child.try_wait() {
                Ok(Some(status)) => break Ok(status),
                Ok(None) => std::thread::sleep(Duration::from_millis(120)),
                Err(e) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    break Err(e);
                }
            }
        }
    })
    .map_err(|e| format!("{code}\n{e}"))?;
    if closing.load(Ordering::Acquire) {
        return Err("cancelled".into());
    }
    if !status.success() {
        let mut detail = Vec::new();
        let _ = log.seek(SeekFrom::Start(0));
        let _ = log.take(2048).read_to_end(&mut detail);
        return Err(format!(
            "{code}\n{}",
            String::from_utf8_lossy(&detail).trim()
        ));
    }
    Ok(())
}

#[derive(Clone, Copy, Default, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Quality {
    #[default]
    Balanced,
    Low,
}

impl Quality {
    fn settings(self) -> (String, &'static str) {
        let (long, short, crf) = match self {
            Self::Balanced => (1920, 1080, "25"),
            Self::Low => (1280, 720, "28"),
        };
        let filter = format!("fps=30,scale=w='min(iw,if(gte(dar,1),{long},{short}))':h='min(ih,if(gte(dar,1),{short},{long}))':force_original_aspect_ratio=decrease:force_divisible_by=2:reset_sar=1:flags=lanczos");
        (filter, crf)
    }
}

// Walk MP4 top-level boxes until the movie header or the media data appears.
fn faststart(path: &Path) -> bool {
    fn check(path: &Path) -> std::io::Result<bool> {
        let mut file = File::open(path)?;
        let len = file.metadata()?.len();
        let mut offset = 0;
        while len.saturating_sub(offset) >= 8 {
            file.seek(SeekFrom::Start(offset))?;
            let mut header = [0; 8];
            file.read_exact(&mut header)?;
            let size = u32::from_be_bytes(header[..4].try_into().unwrap());
            let (size, header_len) = match size {
                0 => (len - offset, 8),
                1 => {
                    let mut large = [0; 8];
                    file.read_exact(&mut large)?;
                    (u64::from_be_bytes(large), 16)
                }
                n => (u64::from(n), 8),
            };
            if size < header_len || size > len - offset {
                return Ok(false);
            }
            match &header[4..] {
                b"moov" => return Ok(true),
                b"mdat" => return Ok(false),
                _ => {}
            }
            offset += size;
        }
        Ok(false)
    }
    check(path).unwrap_or(false)
}

pub fn encode(
    tools: &Tools,
    input: &Path,
    destination: Option<&Path>,
    quality: Quality,
    closing: &AtomicBool,
    notify: impl Fn(Progress) + Sync,
) -> Result<Encoded, String> {
    if !input.is_absolute() || !input.is_file() {
        return Err("input".into());
    }
    let dir = destination.or_else(|| input.parent()).ok_or("folder")?;
    if !dir.is_absolute() || !dir.is_dir() {
        return Err("folder".into());
    }
    let input_bytes = input.metadata().map_err(|e| format!("input\n{e}"))?.len();
    let source = probe(tools, input)?;
    let video = source.video().ok_or("video")?;
    if source.format.format_name.contains("image2") || source.format.format_name.ends_with("_pipe")
    {
        return Err("video".into());
    }
    let mut temp = Builder::new()
        .prefix(".shrink-")
        .suffix(".mp4")
        .tempfile_in(dir)
        .map_err(|e| format!("save\n{e}"))?;
    let (filter, crf) = quality.settings();
    let mut cmd = command(&tools.ffmpeg);
    tools.input_options(&mut cmd);
    cmd.args([
        "-nostdin",
        "-hide_banner",
        "-v",
        "error",
        "-xerror",
        "-y",
        "-progress",
        "pipe:1",
        "-nostats",
        "-protocol_whitelist",
        "file,pipe",
        "-i",
    ])
    .arg(input)
    .args(["-map", &format!("0:{}", video.index)]);
    if let Some(audio) = source.audio() {
        cmd.args(["-map", &format!("0:{}", audio.index)]);
    }
    cmd.args([
        "-map_metadata",
        "-1",
        "-map_chapters",
        "-1",
        "-vf",
        &filter,
        "-c:v",
        "libx264",
        "-pix_fmt",
        "yuv420p",
        "-profile:v",
        "high",
        "-level:v",
        "4.0",
        "-g",
        "60",
        "-keyint_min",
        "60",
        "-sc_threshold",
        "0",
        "-x264-params",
        "aq-mode=3",
        "-preset",
        "slow",
        "-crf",
        crf,
        "-c:a",
        "aac",
        "-b:a",
        "128k",
        "-ar",
        "48000",
        "-ac",
        "2",
        "-movflags",
        "+faststart",
        "-f",
        "mp4",
    ])
    .arg(temp.path());
    run(cmd, closing, "encode", |line| {
        if let Some(micros) = line
            .strip_prefix("out_time_us=")
            .and_then(|v| v.parse::<f64>().ok())
        {
            let percent = source
                .seconds()
                .map(|s| (micros / (s * 10000.0)).clamp(0.0, 99.0) as u8);
            notify(Progress {
                stage: "encoding",
                percent,
            });
        }
    })?;
    notify(Progress {
        stage: "verifying",
        percent: None,
    });
    let out = probe(tools, temp.path()).map_err(|e| format!("verify\n{e}"))?;
    let v = out.video().ok_or("verify")?;
    if v.codec_name.as_deref() != Some("h264")
        || v.pix_fmt.as_deref() != Some("yuv420p")
        || v.avg_frame_rate.as_deref() != Some("30/1")
        || out.seconds().is_none()
        || out.audio().and_then(|a| a.codec_name.as_deref()) != source.audio().map(|_| "aac")
        || !faststart(temp.path())
    {
        return Err("verify".into());
    }
    let mut decode = command(&tools.ffmpeg);
    decode
        .args(["-nostdin", "-v", "error", "-xerror", "-i"])
        .arg(temp.path())
        .args(["-map", "0:v:0", "-map", "0:a:0?", "-f", "null", "-"]);
    run(decode, closing, "verify", |_| {})?;
    let output_bytes = temp
        .as_file()
        .metadata()
        .map_err(|e| format!("save\n{e}"))?
        .len();
    let stem = input
        .file_stem()
        .unwrap_or_else(|| OsStr::new("video"))
        .to_string_lossy();
    for n in 1u32.. {
        let name = if n == 1 {
            format!("{stem}-shrink.mp4")
        } else {
            format!("{stem} ({n})-shrink.mp4")
        };
        let path = dir.join(name);
        match temp.persist_noclobber(&path) {
            Ok(_) => {
                return Ok(Encoded {
                    path,
                    input_bytes,
                    output_bytes,
                })
            }
            Err(err) if err.error.kind() == std::io::ErrorKind::AlreadyExists => temp = err.file,
            Err(err) => return Err(format!("save\n{}", err.error)),
        }
    }
    Err("save".into())
}
