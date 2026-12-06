#[path = "../src/encoder.rs"]
mod encoder;

use encoder::{encode, Quality, Tools};
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::AtomicBool;

#[test]
fn packaged_encoder_handles_audio_silent_video_and_duplicate_names() {
    let bin = std::env::var_os("SHRINK_TEST_BIN_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            std::env::current_exe()
                .unwrap()
                .parent()
                .unwrap()
                .parent()
                .unwrap()
                .to_owned()
        });
    let tools = Tools::beside(&bin.join("shrink")).expect("packaged FFmpeg and FFprobe");
    let scratch = tempfile::tempdir().unwrap();
    let folder = scratch.path().join("Web videos");
    std::fs::create_dir(&folder).unwrap();
    let cancel = AtomicBool::new(false);
    for audio in [true, false] {
        let input = scratch.path().join(if audio {
            "Vår film.mov"
        } else {
            "Stummfilm.mov"
        });
        let mut make = Command::new(&tools.ffmpeg);
        make.args([
            "-nostdin",
            "-v",
            "error",
            "-f",
            "lavfi",
            "-i",
            "testsrc2=size=100x180:rate=60",
        ]);
        if audio {
            make.args(["-f", "lavfi", "-i", "sine=frequency=400", "-c:a", "aac"]);
        }
        assert!(make
            .args(["-t", "1", "-c:v", "mpeg4"])
            .arg(&input)
            .status()
            .unwrap()
            .success());
        let original = std::fs::read(&input).unwrap();
        let dest = audio.then_some(folder.as_path());
        let result = encode(&tools, &input, dest, Quality::Balanced, &cancel, |_| {}).unwrap();
        assert_eq!(result.path.parent(), Some(dest.unwrap_or(scratch.path())));
        assert_eq!(
            result.path.file_name().unwrap().to_string_lossy(),
            format!(
                "{}-shrink.mp4",
                input.file_stem().unwrap().to_string_lossy()
            )
        );
        assert!(result.output_bytes > 0 && result.input_bytes == original.len() as u64);
        let out = Command::new(&tools.ffprobe)
            .args([
                "-v",
                "error",
                "-show_streams",
                "-show_format",
                "-of",
                "json",
            ])
            .arg(&result.path)
            .output()
            .unwrap();
        assert!(out.status.success());
        let info: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(info["streams"][0]["width"], 100);
        assert_eq!(info["streams"][0]["height"], 180);
        assert_eq!(info["streams"][0]["avg_frame_rate"], "30/1");
        assert_eq!(info["streams"][0]["profile"], "High");
        assert_eq!(info["streams"][0]["level"], 40);
        assert!(
            (info["format"]["duration"]
                .as_str()
                .unwrap()
                .parse::<f64>()
                .unwrap()
                - 1.0)
                .abs()
                <= 1.0 / 30.0
        );
        if audio {
            assert_eq!(info["streams"][1]["channels"], 2);
            assert_eq!(info["streams"][1]["sample_rate"], "48000");
            let first = std::fs::read(&result.path).unwrap();
            let duplicate =
                encode(&tools, &input, dest, Quality::Balanced, &cancel, |_| {}).unwrap();
            assert_eq!(
                duplicate.path.file_name().unwrap(),
                "Vår film (2)-shrink.mp4"
            );
            assert_eq!(first, std::fs::read(&result.path).unwrap());
        } else {
            assert_eq!(info["streams"].as_array().unwrap().len(), 1);
        }
        assert_eq!(original, std::fs::read(&input).unwrap());
        println!("Verified {}", result.path.display());
    }
    // Both orientations use the short-edge cap; smaller sources above stay at source size.
    for (size, balanced, low) in [
        ("2048x1152", (1920, 1080), (1280, 720)),
        ("1152x2048", (1080, 1920), (720, 1280)),
    ] {
        let input = scratch.path().join(format!("scene-{size}.mp4"));
        assert!(Command::new(&tools.ffmpeg)
            .args([
                "-nostdin",
                "-v",
                "error",
                "-f",
                "lavfi",
                "-i",
                &format!("testsrc2=size={size}:rate=30"),
                "-frames:v",
                "8",
                "-c:v",
                "mpeg4"
            ])
            .arg(&input)
            .status()
            .unwrap()
            .success());
        for (quality, (width, height)) in [(Quality::Balanced, balanced), (Quality::Low, low)] {
            let output = encode(&tools, &input, None, quality, &cancel, |_| {}).unwrap();
            let out = Command::new(&tools.ffprobe)
                .args([
                    "-v",
                    "error",
                    "-select_streams",
                    "v:0",
                    "-show_entries",
                    "stream=width,height",
                    "-of",
                    "csv=p=0",
                ])
                .arg(output.path)
                .output()
                .unwrap();
            assert!(out.status.success());
            assert_eq!(
                String::from_utf8(out.stdout).unwrap().trim(),
                format!("{width},{height}")
            );
        }
    }
    let bad = scratch.path().join("damaged.mp4");
    std::fs::write(&bad, b"not video").unwrap();
    assert!(encode(&tools, &bad, None, Quality::Balanced, &cancel, |_| {}).is_err());
    assert!(!scratch.path().join("damaged-shrink.mp4").exists());
}
