use crate::error::{FileConverterError, Result};
use crate::path_helpers;
use crate::settings::ConversionPreset;
use crate::types::{EncodingMode, HardwareAccelerationMode, OutputType, VideoEncodingSpeed};
use regex::Regex;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::LazyLock;
use std::time::Duration;

static DURATION_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"Duration:\s*(?P<h>[0-9]{2,}):(?P<m>[0-9]{2}):(?P<s>[0-9]{2})\.(?P<ms>[0-9]{2})")
        .expect("ffmpeg Duration pattern is a valid regex")
});

static PROGRESS_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"time=\s*(?P<h>[0-9]{2,}):(?P<m>[0-9]{2}):(?P<s>[0-9]{2})\.(?P<ms>[0-9]{2})")
        .expect("ffmpeg progress pattern is a valid regex")
});

#[derive(Debug, Clone)]
pub struct FfmpegPass {
    pub name: String,
    pub arguments: Vec<String>,
    pub file_to_delete: Option<PathBuf>,
}

pub fn get_ffmpeg_path() -> PathBuf {
    // 1. Check local app data bin folder
    let local_app_data = std::env::var("LOCALAPPDATA").unwrap_or_default();
    let app_data_ffmpeg = Path::new(&local_app_data)
        .join("FileConverter")
        .join("bin")
        .join("ffmpeg.exe");
    if app_data_ffmpeg.exists() {
        return app_data_ffmpeg;
    }

    // 2. Check local directory / exe-dir
    if let Ok(mut exe_path) = std::env::current_exe() {
        exe_path.pop();
        let path = exe_path.join("ffmpeg.exe");
        if path.exists() {
            return path;
        }
    }

    // 3. Check system PATH
    if let Some(path) = path_helpers::find_in_path("ffmpeg.exe") {
        return path;
    }
    if let Some(path) = path_helpers::find_in_path("ffmpeg") {
        return path;
    }

    app_data_ffmpeg
}

static DETECTED_HW_ACCEL: LazyLock<HardwareAccelerationMode> = LazyLock::new(|| {
    let ffmpeg_path = get_ffmpeg_path();
    let mut cmd = Command::new(&ffmpeg_path);
    path_helpers::hide_console_window(&mut cmd).arg("-encoders");
    if let Ok(output) = cmd.output() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        if stdout.contains("nvenc") {
            return HardwareAccelerationMode::Cuda;
        }
        if stdout.contains("amf") {
            return HardwareAccelerationMode::Amf;
        }
        if stdout.contains("qsv") {
            return HardwareAccelerationMode::Qsv;
        }
    }
    HardwareAccelerationMode::Off
});

pub fn detect_best_hardware_acceleration() -> HardwareAccelerationMode {
    *DETECTED_HW_ACCEL
}

pub fn compute_audio_filter_args(preset: &ConversionPreset) -> Option<String> {
    let mut filters = Vec::new();
    let normalize = preset
        .get_setting_value("AudioNormalize")
        .or_else(|| preset.get_setting_value("AudioLoudnorm"))
        .and_then(|v| v.parse::<bool>().ok())
        .unwrap_or(false)
        || preset.name.to_lowercase().contains("loudnorm")
        || preset.name.to_lowercase().contains("normalize");

    if normalize {
        filters.push("loudnorm=I=-16:TP=-1.5:LRA=11");
    }

    if !filters.is_empty() {
        Some(filters.join(","))
    } else {
        None
    }
}

/// Builds a collision-free path inside the system temp directory without
/// creating the file (FFmpeg needs to create it itself).
fn unique_temp_path(extension: &str) -> PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = COUNTER.fetch_add(1, Ordering::Relaxed);

    std::env::temp_dir().join(format!(
        "fc_{}_{}_{}.{}",
        std::process::id(),
        nanos,
        seq,
        extension
    ))
}

pub fn tokenize_command(cmd: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut quote_char = ' ';

    for c in cmd.chars() {
        match c {
            '"' | '\'' if !in_quotes => {
                in_quotes = true;
                quote_char = c;
            }
            c if in_quotes && c == quote_char => {
                in_quotes = false;
            }
            c if c.is_whitespace() && !in_quotes => {
                if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
            }
            _ => {
                current.push(c);
            }
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}

pub fn get_ffmpeg_passes(
    preset: &ConversionPreset,
    input_path: &str,
    output_path: &str,
    hw_accel: HardwareAccelerationMode,
) -> Result<Vec<FfmpegPass>> {
    let mut passes = Vec::new();
    let mut base_args = vec!["-n".to_string()];

    let resolved_hw_accel = match hw_accel {
        HardwareAccelerationMode::Auto => detect_best_hardware_acceleration(),
        other => other,
    };

    let mut hw_input_args = Vec::new();
    match resolved_hw_accel {
        HardwareAccelerationMode::Cuda => {
            hw_input_args.push("-hwaccel".to_string());
            hw_input_args.push("cuda".to_string());
        }
        HardwareAccelerationMode::Amf => {
            hw_input_args.push("-hwaccel".to_string());
            hw_input_args.push("d3d11va".to_string());
        }
        HardwareAccelerationMode::Qsv => {
            hw_input_args.push("-hwaccel".to_string());
            hw_input_args.push("qsv".to_string());
        }
        _ => {}
    }

    // Attach hardware acceleration before input file for video targets
    let is_video_output = matches!(
        preset.output_type,
        OutputType::Mp4
            | OutputType::Mov
            | OutputType::Avi
            | OutputType::Mkv
            | OutputType::Webm
            | OutputType::Ogv
    );
    if is_video_output {
        base_args.extend(hw_input_args);
    }

    // Helper to check custom command
    let custom_cmd_enabled = preset
        .get_setting_value("EnableFFMPEGCustomCommand")
        .and_then(|v| v.parse::<bool>().ok())
        .unwrap_or(false);

    if custom_cmd_enabled {
        let custom_cmd = preset
            .get_setting_value("FFMPEGCustomCommand")
            .unwrap_or("");
        let mut arguments = base_args.clone();
        arguments.push("-i".to_string());
        arguments.push(input_path.to_string());

        for token in tokenize_command(custom_cmd) {
            arguments.push(token);
        }

        arguments.push(output_path.to_string());
        passes.push(FfmpegPass {
            name: "Conversion".to_string(),
            arguments,
            file_to_delete: None,
        });
        return Ok(passes);
    }

    let mp3_metadata = vec![
        "-id3v2_version".to_string(),
        "3".to_string(),
        "-write_id3v1".to_string(),
        "1".to_string(),
    ];
    let aac_metadata = vec!["-write_apetag".to_string(), "1".to_string()];

    match preset.output_type {
        OutputType::Aac | OutputType::M4a => {
            let channel_args = compute_audio_channel_args(preset);
            let bitrate = preset
                .get_setting_value("AudioBitrate")
                .and_then(|v| v.parse::<i32>().ok())
                .unwrap_or(128);
            let quality = aac_bitrate_to_quality_index(bitrate);

            let mut arguments = base_args.clone();
            arguments.push("-i".to_string());
            arguments.push(input_path.to_string());
            arguments.push("-vn".to_string());
            arguments.push("-c:a".to_string());
            arguments.push("aac".to_string());
            arguments.push("-q:a".to_string());
            arguments.push(quality);
            if !channel_args.is_empty() {
                arguments.push("-ac".to_string());
                arguments.push(channel_args);
            }
            if let Some(af) = compute_audio_filter_args(preset) {
                arguments.push("-af".to_string());
                arguments.push(af);
            }
            if preset.output_type == OutputType::Aac {
                arguments.extend(aac_metadata);
            }
            arguments.push(output_path.to_string());

            passes.push(FfmpegPass {
                name: "Conversion".to_string(),
                arguments,
                file_to_delete: None,
            });
        }
        OutputType::Aiff => {
            let channel_args = compute_audio_channel_args(preset);
            let mut arguments = base_args.clone();
            arguments.push("-i".to_string());
            arguments.push(input_path.to_string());
            arguments.push("-vn".to_string());
            arguments.push("-c:a".to_string());
            arguments.push("pcm_s16be".to_string());
            if !channel_args.is_empty() {
                arguments.push("-ac".to_string());
                arguments.push(channel_args);
            }
            if let Some(af) = compute_audio_filter_args(preset) {
                arguments.push("-af".to_string());
                arguments.push(af);
            }
            arguments.push(output_path.to_string());

            passes.push(FfmpegPass {
                name: "Conversion".to_string(),
                arguments,
                file_to_delete: None,
            });
        }
        OutputType::Opus => {
            let channel_args = compute_audio_channel_args(preset);
            let bitrate = preset
                .get_setting_value("AudioBitrate")
                .and_then(|v| v.parse::<i32>().ok())
                .unwrap_or(128);

            let mut arguments = base_args.clone();
            arguments.push("-i".to_string());
            arguments.push(input_path.to_string());
            arguments.push("-vn".to_string());
            arguments.push("-c:a".to_string());
            arguments.push("libopus".to_string());
            arguments.push("-b:a".to_string());
            arguments.push(format!("{}k", bitrate));
            if !channel_args.is_empty() {
                arguments.push("-ac".to_string());
                arguments.push(channel_args);
            }
            if let Some(af) = compute_audio_filter_args(preset) {
                arguments.push("-af".to_string());
                arguments.push(af);
            }
            arguments.push(output_path.to_string());

            passes.push(FfmpegPass {
                name: "Conversion".to_string(),
                arguments,
                file_to_delete: None,
            });
        }
        OutputType::Avi => {
            let quality = preset
                .get_setting_value("VideoQuality")
                .and_then(|v| v.parse::<i32>().ok())
                .unwrap_or(27);
            let audio_bitrate = preset
                .get_setting_value("AudioBitrate")
                .and_then(|v| v.parse::<i32>().ok())
                .unwrap_or(190);
            let enable_audio = preset
                .get_setting_value("EnableAudio")
                .and_then(|v| v.parse::<bool>().ok())
                .unwrap_or(true);

            let mut arguments = base_args.clone();
            arguments.push("-i".to_string());
            arguments.push(input_path.to_string());
            arguments.push("-c:v".to_string());
            arguments.push("mpeg4".to_string());
            arguments.push("-vtag".to_string());
            arguments.push("xvid".to_string());
            arguments.push("-qscale:v".to_string());
            arguments.push((31 - quality).to_string());
            arguments.push("-pix_fmt".to_string());
            arguments.push("yuv420p".to_string());

            if enable_audio {
                arguments.push("-c:a".to_string());
                arguments.push("libmp3lame".to_string());
                arguments.push("-qscale:a".to_string());
                arguments.push(mp3_vbr_bitrate_to_quality_index(audio_bitrate)?.to_string());
            } else {
                arguments.push("-an".to_string());
            }

            let transform = compute_transform_args(preset, resolved_hw_accel);
            if !transform.is_empty() {
                arguments.push("-vf".to_string());
                arguments.push(transform);
            }
            arguments.extend(mp3_metadata);
            arguments.push(output_path.to_string());

            passes.push(FfmpegPass {
                name: "Conversion".to_string(),
                arguments,
                file_to_delete: None,
            });
        }
        OutputType::Flac => {
            let channel_args = compute_audio_channel_args(preset);
            let mut arguments = base_args.clone();
            arguments.push("-i".to_string());
            arguments.push(input_path.to_string());
            arguments.push("-compression_level".to_string());
            arguments.push("12".to_string());
            if !channel_args.is_empty() {
                arguments.push("-ac".to_string());
                arguments.push(channel_args);
            }
            if let Some(af) = compute_audio_filter_args(preset) {
                arguments.push("-af".to_string());
                arguments.push(af);
            }
            arguments.push(output_path.to_string());

            passes.push(FfmpegPass {
                name: "Conversion".to_string(),
                arguments,
                file_to_delete: None,
            });
        }
        OutputType::Gif => {
            // Two-pass palette generation. The palette pass deliberately omits
            // `fps`: a single-frame source combined with `scale` + `fps` can
            // emit an empty palette file, which then breaks the second pass.
            let palette_path = unique_temp_path("png");

            let base_transform = compute_transform_args(preset, resolved_hw_accel);
            let fps = preset
                .get_setting_value("VideoFramesPerSecond")
                .and_then(|v| v.trim().parse::<i32>().ok())
                .unwrap_or(15);

            // Pass 1: PaletteGen
            let mut args1 = base_args.clone();
            args1.push("-i".to_string());
            args1.push(input_path.to_string());
            args1.push("-vf".to_string());
            args1.push(if base_transform.is_empty() {
                "palettegen".to_string()
            } else {
                format!("{},palettegen", base_transform)
            });
            // Force exactly one palette frame to be written.
            args1.push("-frames:v".to_string());
            args1.push("1".to_string());
            args1.push("-update".to_string());
            args1.push("1".to_string());
            args1.push(palette_path.to_string_lossy().to_string());

            passes.push(FfmpegPass {
                name: "Indexing colors".to_string(),
                arguments: args1,
                file_to_delete: None,
            });

            // Pass 2: PaletteUse
            let video_chain = if base_transform.is_empty() {
                format!("fps={}", fps)
            } else {
                format!("{},fps={}", base_transform, fps)
            };
            let mut args2 = base_args.clone();
            args2.push("-i".to_string());
            args2.push(input_path.to_string());
            args2.push("-i".to_string());
            args2.push(palette_path.to_string_lossy().to_string());
            // The palette frame must not be rescaled, so an explicit
            // filter_complex graph is used instead of the blanket `-lavfi`.
            args2.push("-filter_complex".to_string());
            args2.push(format!("[0:v]{}[x];[x][1:v]paletteuse", video_chain));
            args2.push(output_path.to_string());

            passes.push(FfmpegPass {
                name: "Conversion".to_string(),
                arguments: args2,
                // The palette is deleted only after the final pass consumed it.
                file_to_delete: Some(palette_path.clone()),
            });
        }
        OutputType::Ico => {
            let mut arguments = base_args.clone();
            arguments.push("-i".to_string());
            arguments.push(input_path.to_string());
            arguments.push(output_path.to_string());
            passes.push(FfmpegPass {
                name: "Conversion".to_string(),
                arguments,
                file_to_delete: None,
            });
        }
        OutputType::Jpg => {
            let quality = preset
                .get_setting_value("ImageQuality")
                .and_then(|v| v.parse::<i32>().ok())
                .unwrap_or(90);
            let scale_factor = preset
                .get_setting_value("ImageScale")
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(1.0);

            let mut arguments = base_args.clone();
            arguments.push("-i".to_string());
            arguments.push(input_path.to_string());
            arguments.push("-q:v".to_string());
            arguments.push((31 - (quality * 30 / 100)).to_string()); // Map 1-100 to 31-1 range approximately

            if (scale_factor - 1.0).abs() >= 0.005 {
                arguments.push("-vf".to_string());
                arguments.push(format!(
                    "scale=iw*{:.2}:ih*{:.2}",
                    scale_factor, scale_factor
                ));
            }
            arguments.push(output_path.to_string());

            passes.push(FfmpegPass {
                name: "Conversion".to_string(),
                arguments,
                file_to_delete: None,
            });
        }
        OutputType::Mp3 => {
            let channel_args = compute_audio_channel_args(preset);
            let encoding_mode = preset
                .get_setting_value("AudioEncodingMode")
                .and_then(|v| {
                    if v == "Mp3VBR" {
                        Some(EncodingMode::Mp3Vbr)
                    } else if v == "Mp3CBR" {
                        Some(EncodingMode::Mp3Cbr)
                    } else {
                        None
                    }
                })
                .unwrap_or(EncodingMode::Mp3Vbr);
            let bitrate = preset
                .get_setting_value("AudioBitrate")
                .and_then(|v| v.parse::<i32>().ok())
                .unwrap_or(190);

            let mut arguments = base_args.clone();
            arguments.push("-i".to_string());
            arguments.push(input_path.to_string());
            arguments.push("-codec:a".to_string());
            arguments.push("libmp3lame".to_string());

            match encoding_mode {
                EncodingMode::Mp3Vbr => {
                    arguments.push("-q:a".to_string());
                    arguments.push(mp3_vbr_bitrate_to_quality_index(bitrate)?.to_string());
                }
                EncodingMode::Mp3Cbr => {
                    arguments.push("-b:a".to_string());
                    arguments.push(format!("{}k", bitrate));
                }
                _ => {}
            }

            if !channel_args.is_empty() {
                arguments.push("-ac".to_string());
                arguments.push(channel_args);
            }
            if let Some(af) = compute_audio_filter_args(preset) {
                arguments.push("-af".to_string());
                arguments.push(af);
            }
            arguments.extend(mp3_metadata);
            arguments.push(output_path.to_string());

            passes.push(FfmpegPass {
                name: "Conversion".to_string(),
                arguments,
                file_to_delete: None,
            });
        }
        OutputType::Mkv | OutputType::Mov | OutputType::Mp4 => {
            let quality = preset
                .get_setting_value("VideoQuality")
                .and_then(|v| v.parse::<i32>().ok())
                .unwrap_or(30);
            let audio_bitrate = preset
                .get_setting_value("AudioBitrate")
                .and_then(|v| v.parse::<i32>().ok())
                .unwrap_or(155);
            let speed_val = preset
                .get_setting_value("VideoEncodingSpeed")
                .unwrap_or("Medium");
            let enable_audio = preset
                .get_setting_value("EnableAudio")
                .and_then(|v| v.parse::<bool>().ok())
                .unwrap_or(true);

            let speed = match speed_val {
                "UltraFast" => VideoEncodingSpeed::UltraFast,
                "SuperFast" => VideoEncodingSpeed::SuperFast,
                "VeryFast" => VideoEncodingSpeed::VeryFast,
                "Faster" => VideoEncodingSpeed::Faster,
                "Fast" => VideoEncodingSpeed::Fast,
                "Medium" => VideoEncodingSpeed::Medium,
                "Slow" => VideoEncodingSpeed::Slow,
                "Slower" => VideoEncodingSpeed::Slower,
                "VerySlow" => VideoEncodingSpeed::VerySlow,
                _ => VideoEncodingSpeed::Medium,
            };

            let mut arguments = base_args.clone();
            let mut hw_accel_arg = Vec::new();
            let mut video_codec = "libx264".to_string();
            let mut video_codec_args = vec![
                "-preset".to_string(),
                h264_encoding_speed_to_preset(speed).to_string(),
                "-crf".to_string(),
                (51 - quality).to_string(),
            ];

            match resolved_hw_accel {
                HardwareAccelerationMode::Cuda => {
                    video_codec = "h264_nvenc".to_string();
                    let qp = 51 - quality;
                    video_codec_args = vec![
                        "-preset".to_string(),
                        h264_encoding_speed_to_nvenc_preset(speed).to_string(),
                        "-rc".to_string(),
                        "constqp".to_string(),
                        "-qp".to_string(),
                        qp.to_string(),
                    ];
                    hw_accel_arg = vec![
                        "-hwaccel".to_string(),
                        "cuda".to_string(),
                        "-hwaccel_output_format".to_string(),
                        "cuda".to_string(),
                    ];
                }
                HardwareAccelerationMode::Amf => {
                    let qp = 51 - quality;
                    let b_qp = std::cmp::min(51, qp + 2);
                    video_codec = "h264_amf".to_string();
                    video_codec_args = vec![
                        "-usage".to_string(),
                        "transcoding".to_string(),
                        "-quality".to_string(),
                        h264_encoding_speed_to_amf_quality(speed).to_string(),
                        "-qp_i".to_string(),
                        qp.to_string(),
                        "-qp_p".to_string(),
                        qp.to_string(),
                        "-qp_b".to_string(),
                        b_qp.to_string(),
                    ];
                }
                HardwareAccelerationMode::Qsv => {
                    video_codec = "h264_qsv".to_string();
                    video_codec_args =
                        vec!["-global_quality".to_string(), (51 - quality).to_string()];
                }
                _ => {}
            }

            arguments.extend(hw_accel_arg);
            arguments.push("-i".to_string());
            arguments.push(input_path.to_string());
            arguments.push("-c:v".to_string());
            arguments.push(video_codec);
            arguments.extend(video_codec_args);

            if enable_audio {
                arguments.push("-c:a".to_string());
                arguments.push("aac".to_string());
                arguments.push("-qscale:a".to_string());
                arguments.push(aac_bitrate_to_quality_index(audio_bitrate));
            } else {
                arguments.push("-an".to_string());
            }

            let transform = compute_transform_args(preset, resolved_hw_accel);
            if !transform.is_empty() {
                arguments.push("-vf".to_string());
                arguments.push(transform);
            }
            arguments.push(output_path.to_string());

            passes.push(FfmpegPass {
                name: "Conversion".to_string(),
                arguments,
                file_to_delete: None,
            });
        }
        OutputType::Ogg => {
            let channel_args = compute_audio_channel_args(preset);
            let bitrate = preset
                .get_setting_value("AudioBitrate")
                .and_then(|v| v.parse::<i32>().ok())
                .unwrap_or(160);

            let mut arguments = base_args.clone();
            arguments.push("-i".to_string());
            arguments.push(input_path.to_string());
            arguments.push("-vn".to_string());
            arguments.push("-codec:a".to_string());
            arguments.push("libvorbis".to_string());
            arguments.push("-qscale:a".to_string());
            arguments.push(ogg_vbr_bitrate_to_quality_index(bitrate)?.to_string());
            if !channel_args.is_empty() {
                arguments.push("-ac".to_string());
                arguments.push(channel_args);
            }
            if let Some(af) = compute_audio_filter_args(preset) {
                arguments.push("-af".to_string());
                arguments.push(af);
            }
            arguments.push(output_path.to_string());

            passes.push(FfmpegPass {
                name: "Conversion".to_string(),
                arguments,
                file_to_delete: None,
            });
        }
        OutputType::Ogv => {
            let quality = preset
                .get_setting_value("VideoQuality")
                .and_then(|v| v.parse::<i32>().ok())
                .unwrap_or(8);
            let audio_bitrate = preset
                .get_setting_value("AudioBitrate")
                .and_then(|v| v.parse::<i32>().ok())
                .unwrap_or(160);
            let enable_audio = preset
                .get_setting_value("EnableAudio")
                .and_then(|v| v.parse::<bool>().ok())
                .unwrap_or(true);

            if !ffmpeg_has_encoder("libtheora") {
                return Err(FileConverterError::Ffmpeg(
                    "The available FFmpeg build does not include the 'libtheora' encoder, so OGV \
                     (Theora) output is unavailable. Use a full FFmpeg build (for example the \
                     'essentials' release the app can download automatically)."
                        .to_string(),
                ));
            }

            let mut arguments = base_args.clone();
            arguments.push("-i".to_string());
            arguments.push(input_path.to_string());
            arguments.push("-codec:v".to_string());
            arguments.push("libtheora".to_string());
            arguments.push("-qscale:v".to_string());
            arguments.push(quality.to_string());
            arguments.push("-pix_fmt".to_string());
            arguments.push("yuv420p".to_string());

            if enable_audio {
                arguments.push("-codec:a".to_string());
                arguments.push("libvorbis".to_string());
                arguments.push("-qscale:a".to_string());
                arguments.push(ogg_vbr_bitrate_to_quality_index(audio_bitrate)?.to_string());
            } else {
                arguments.push("-an".to_string());
            }

            let transform = compute_transform_args(preset, resolved_hw_accel);
            if !transform.is_empty() {
                arguments.push("-vf".to_string());
                arguments.push(transform);
            }
            arguments.push(output_path.to_string());

            passes.push(FfmpegPass {
                name: "Conversion".to_string(),
                arguments,
                file_to_delete: None,
            });
        }
        OutputType::Png => {
            let scale_factor = preset
                .get_setting_value("ImageScale")
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(1.0);
            let mut arguments = base_args.clone();
            arguments.push("-i".to_string());
            arguments.push(input_path.to_string());
            arguments.push("-compression_level".to_string());
            arguments.push("100".to_string());

            if (scale_factor - 1.0).abs() >= 0.005 {
                arguments.push("-vf".to_string());
                arguments.push(format!(
                    "scale=iw*{:.2}:ih*{:.2}",
                    scale_factor, scale_factor
                ));
            }
            arguments.push(output_path.to_string());

            passes.push(FfmpegPass {
                name: "Conversion".to_string(),
                arguments,
                file_to_delete: None,
            });
        }
        OutputType::Wav => {
            let channel_args = compute_audio_channel_args(preset);
            let encoding_val = preset
                .get_setting_value("AudioEncodingMode")
                .unwrap_or("Wav16");
            let codec = match encoding_val {
                "Wav8" => "pcm_s8le",
                "Wav16" => "pcm_s16le",
                "Wav24" => "pcm_s24le",
                "Wav32" => "pcm_s32le",
                _ => "pcm_s16le",
            };

            let mut arguments = base_args.clone();
            arguments.push("-i".to_string());
            arguments.push(input_path.to_string());
            arguments.push("-acodec".to_string());
            arguments.push(codec.to_string());
            if !channel_args.is_empty() {
                arguments.push("-ac".to_string());
                arguments.push(channel_args);
            }
            if let Some(af) = compute_audio_filter_args(preset) {
                arguments.push("-af".to_string());
                arguments.push(af);
            }
            arguments.push(output_path.to_string());

            passes.push(FfmpegPass {
                name: "Conversion".to_string(),
                arguments,
                file_to_delete: None,
            });
        }
        OutputType::Webm => {
            let quality = preset
                .get_setting_value("VideoQuality")
                .and_then(|v| v.parse::<i32>().ok())
                .unwrap_or(40);
            let audio_bitrate = preset
                .get_setting_value("AudioBitrate")
                .and_then(|v| v.parse::<i32>().ok())
                .unwrap_or(160);
            let enable_audio = preset
                .get_setting_value("EnableAudio")
                .and_then(|v| v.parse::<bool>().ok())
                .unwrap_or(true);

            let mut arguments = base_args.clone();
            arguments.push("-i".to_string());
            arguments.push(input_path.to_string());
            arguments.push("-c:v".to_string());
            arguments.push("libvpx-vp9".to_string());

            // VP9/VP8 in WebM only accepts yuv420p (and even dimensions), which
            // the encoder otherwise refuses for e.g. GIF or odd-sized sources.
            arguments.push("-pix_fmt".to_string());
            arguments.push("yuv420p".to_string());

            if quality == 63 {
                arguments.push("-lossless".to_string());
                arguments.push("1".to_string());
            } else {
                arguments.push("-crf".to_string());
                arguments.push((63 - quality).to_string());
                arguments.push("-b:v".to_string());
                arguments.push("0".to_string());
            }

            if enable_audio {
                arguments.push("-c:a".to_string());
                arguments.push("libvorbis".to_string());
                arguments.push("-qscale:a".to_string());
                arguments.push(ogg_vbr_bitrate_to_quality_index(audio_bitrate)?.to_string());
            } else {
                arguments.push("-an".to_string());
            }

            let transform = compute_transform_args(preset, resolved_hw_accel);
            if !transform.is_empty() {
                arguments.push("-vf".to_string());
                arguments.push(transform);
            }
            arguments.push(output_path.to_string());

            passes.push(FfmpegPass {
                name: "Conversion".to_string(),
                arguments,
                file_to_delete: None,
            });
        }
        OutputType::Webp => {
            let base_transform = compute_transform_args(preset, resolved_hw_accel);
            let fps = preset
                .get_setting_value("VideoFramesPerSecond")
                .and_then(|v| v.trim().parse::<i32>().ok())
                .unwrap_or(15);
            let video_chain = if base_transform.is_empty() {
                format!("fps={}", fps)
            } else {
                format!("{},fps={}", base_transform, fps)
            };

            let mut arguments = base_args.clone();
            arguments.push("-i".to_string());
            arguments.push(input_path.to_string());
            arguments.push("-c:v".to_string());
            arguments.push("libwebp".to_string());
            arguments.push("-loop".to_string());
            arguments.push("0".to_string());
            arguments.push("-vf".to_string());
            arguments.push(video_chain);
            arguments.push(output_path.to_string());

            passes.push(FfmpegPass {
                name: "WebP Conversion".to_string(),
                arguments,
                file_to_delete: None,
            });
        }
        OutputType::Jxl => {
            let mut arguments = base_args.clone();
            arguments.push("-i".to_string());
            arguments.push(input_path.to_string());
            arguments.push("-c:v".to_string());
            arguments.push("libjxl".to_string());

            let transform = compute_transform_args(preset, resolved_hw_accel);
            if !transform.is_empty() {
                arguments.push("-vf".to_string());
                arguments.push(transform);
            }
            arguments.push(output_path.to_string());

            passes.push(FfmpegPass {
                name: "JPEG XL Conversion".to_string(),
                arguments,
                file_to_delete: None,
            });
        }
        _ => {
            return Err(FileConverterError::Ffmpeg(format!(
                "FFMpeg engine does not support output type {:?}",
                preset.output_type
            )));
        }
    }

    Ok(passes)
}

fn compute_audio_channel_args(preset: &ConversionPreset) -> String {
    let channels = preset
        .get_setting_value("AudioChannelCount")
        .and_then(|v| v.parse::<i32>().ok())
        .unwrap_or(0);
    if channels > 0 {
        channels.to_string()
    } else {
        String::new()
    }
}

fn compute_transform_args(preset: &ConversionPreset, hw_accel: HardwareAccelerationMode) -> String {
    let scale_factor = preset
        .get_setting_value("VideoScale")
        .and_then(|v| v.trim().replace(',', ".").parse::<f32>().ok())
        .unwrap_or(1.0);
    let rotation = preset
        .get_setting_value("VideoRotation")
        .and_then(|v| v.trim().replace(',', ".").parse::<f32>().ok())
        .unwrap_or(0.0);

    let is_h264 = matches!(
        preset.output_type,
        OutputType::Mkv | OutputType::Mov | OutputType::Mp4
    );
    let is_video = is_h264
        || matches!(
            preset.output_type,
            OutputType::Avi | OutputType::Webm | OutputType::Ogv
        );

    let mut scale_args = String::new();
    if is_h264 {
        match hw_accel {
            HardwareAccelerationMode::Cuda => {
                scale_args = format!(
                    "scale_cuda=trunc(iw*{:.2}/2)*2:trunc(ih*{:.2}/2)*2:format=yuv420p",
                    scale_factor, scale_factor
                );
            }
            _ => {
                scale_args = format!(
                    "scale=trunc(iw*{:.2}/2)*2:trunc(ih*{:.2}/2)*2",
                    scale_factor, scale_factor
                );
            }
        }
    } else if is_video {
        // mpeg4, VP9 and Theora all require even dimensions, so the
        // even-dimension form is emitted even at 100% scale.
        scale_args = format!(
            "scale=trunc(iw*{:.2}/2)*2:trunc(ih*{:.2}/2)*2",
            scale_factor, scale_factor
        );
    } else if (scale_factor - 1.0).abs() >= 0.005 {
        scale_args = format!("scale=iw*{:.2}:ih*{:.2}", scale_factor, scale_factor);
    }

    let mut rotation_args = String::new();
    let normalized = rotation.rem_euclid(360.0);
    if normalized >= 45.0 {
        match ((normalized / 90.0).round() as u32) % 4 {
            // 90 clockwise
            1 => rotation_args = "transpose=1".to_string(),
            2 => rotation_args = "vflip,hflip".to_string(),
            // 90 counter clockwise
            3 => rotation_args = "transpose=2".to_string(),
            _ => {}
        }
    }

    let mut transform = String::new();
    if !scale_args.is_empty() {
        transform.push_str(&scale_args);
    }

    if !rotation_args.is_empty() {
        if !transform.is_empty() {
            transform.push(',');
        }
        transform.push_str(&rotation_args);
    }

    if hw_accel != HardwareAccelerationMode::Cuda && is_h264 {
        if !transform.is_empty() {
            transform.push(',');
        }
        transform.push_str("format=yuv420p");
    }

    transform
}

pub fn aac_bitrate_to_quality_index(bitrate: i32) -> String {
    let q = match bitrate {
        460 => "3.9",
        340 => "3",
        256 => "2.2",
        224 => "1.9",
        192 => "1.6",
        155 => "1.3",
        128 => "1",
        112 => "0.9",
        96 => "0.75",
        80 => "0.6",
        64 => "0.45",
        48 => "0.3",
        32 => "0.2",
        16 => "0.1",
        _ => "1.3", // default fallback
    };
    q.to_string()
}

pub fn mp3_vbr_bitrate_to_quality_index(bitrate: i32) -> Result<i32> {
    let q = match bitrate {
        b if b >= 235 => 0,
        b if b >= 210 => 1,
        b if b >= 185 => 2,
        b if b >= 170 => 3,
        b if b >= 150 => 4,
        b if b >= 125 => 5,
        b if b >= 110 => 6,
        b if b >= 95 => 7,
        b if b >= 75 => 8,
        _ => 9,
    };
    Ok(q)
}

pub fn ogg_vbr_bitrate_to_quality_index(bitrate: i32) -> Result<i32> {
    let q = match bitrate {
        b if b >= 450 => 10,
        b if b >= 300 => 9,
        b if b >= 240 => 8,
        b if b >= 210 => 7,
        b if b >= 180 => 6,
        b if b >= 150 => 5,
        b if b >= 120 => 4,
        b if b >= 105 => 3,
        b if b >= 90 => 2,
        b if b >= 75 => 1,
        b if b >= 60 => 0,
        b if b >= 40 => -1,
        _ => -2,
    };
    Ok(q)
}

pub fn h264_encoding_speed_to_preset(speed: VideoEncodingSpeed) -> &'static str {
    match speed {
        VideoEncodingSpeed::UltraFast => "ultrafast",
        VideoEncodingSpeed::SuperFast => "superfast",
        VideoEncodingSpeed::VeryFast => "veryfast",
        VideoEncodingSpeed::Faster => "faster",
        VideoEncodingSpeed::Fast => "fast",
        VideoEncodingSpeed::Medium => "medium",
        VideoEncodingSpeed::Slow => "slow",
        VideoEncodingSpeed::Slower => "slower",
        VideoEncodingSpeed::VerySlow => "veryslow",
    }
}

pub fn h264_encoding_speed_to_nvenc_preset(speed: VideoEncodingSpeed) -> &'static str {
    match speed {
        VideoEncodingSpeed::UltraFast => "p1",
        VideoEncodingSpeed::SuperFast => "p2",
        VideoEncodingSpeed::VeryFast => "p3",
        VideoEncodingSpeed::Faster | VideoEncodingSpeed::Fast | VideoEncodingSpeed::Medium => "p4",
        VideoEncodingSpeed::Slow => "p5",
        VideoEncodingSpeed::Slower => "p6",
        VideoEncodingSpeed::VerySlow => "p7",
    }
}

pub fn h264_encoding_speed_to_amf_quality(speed: VideoEncodingSpeed) -> &'static str {
    match speed {
        VideoEncodingSpeed::UltraFast
        | VideoEncodingSpeed::SuperFast
        | VideoEncodingSpeed::VeryFast
        | VideoEncodingSpeed::Faster
        | VideoEncodingSpeed::Fast => "speed",
        VideoEncodingSpeed::Medium | VideoEncodingSpeed::Slow => "balanced",
        VideoEncodingSpeed::Slower | VideoEncodingSpeed::VerySlow => "quality",
    }
}

/// Checks whether the resolved FFmpeg binary exposes a given encoder.
///
/// Lets the caller produce an actionable error instead of FFmpeg's terse
/// "Error selecting an encoder" when a build lacks e.g. `libtheora`.
pub fn ffmpeg_has_encoder(encoder: &str) -> bool {
    static ENCODER_CACHE: LazyLock<parking_lot::Mutex<std::collections::HashMap<String, bool>>> =
        LazyLock::new(|| parking_lot::Mutex::new(std::collections::HashMap::new()));

    if let Some(cached) = ENCODER_CACHE.lock().get(encoder) {
        return *cached;
    }

    let path = resolve_ffmpeg_path();
    let mut cmd = Command::new(&path);
    path_helpers::hide_console_window(&mut cmd).args(["-hide_banner", "-encoders"]);
    let available = match cmd.output() {
        Ok(output) => String::from_utf8_lossy(&output.stdout).lines().any(|line| {
            let mut fields = line.split_whitespace();
            // Format: " V....D libtheora           libtheora ..."
            fields.any(|f| f == encoder)
        }),
        Err(_) => false,
    };

    ENCODER_CACHE.lock().insert(encoder.to_string(), available);
    available
}

/// Locates a usable FFmpeg binary, downloading it on first use.
fn resolve_ffmpeg_path() -> PathBuf {
    let existing = get_ffmpeg_path();
    if existing.exists() {
        return existing;
    }
    if let Ok(downloaded) = crate::ffmpeg_download::ensure_ffmpeg_available() {
        return downloaded;
    }
    existing
}

pub fn run_ffmpeg_pass(
    pass: &FfmpegPass,
    _input_path: &str,
    _output_path: &str,
    progress_callback: &dyn Fn(f32, &str),
) -> Result<()> {
    let ffmpeg_path = resolve_ffmpeg_path();
    if !ffmpeg_path.exists() {
        return Err(FileConverterError::Ffmpeg(
            "FFmpeg is not available. Install ffmpeg.exe next to the application, add it to \
             PATH, or allow the automatic download to complete."
                .to_string(),
        ));
    }

    struct FileCleanupGuard<'a>(&'a Option<PathBuf>);
    impl Drop for FileCleanupGuard<'_> {
        fn drop(&mut self) {
            if let Some(path) = self.0 {
                let _ = std::fs::remove_file(path);
            }
        }
    }
    let _cleanup_guard = FileCleanupGuard(&pass.file_to_delete);

    use std::io::Read;

    tracing::debug!(
        path = %ffmpeg_path.display(),
        args = ?pass.arguments,
        "Invoking ffmpeg pass: {}",
        pass.name
    );

    let mut cmd = Command::new(&ffmpeg_path);
    path_helpers::hide_console_window(&mut cmd)
        .args(&pass.arguments)
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| {
        FileConverterError::Ffmpeg(format!("Failed to start FFmpeg process: {:?}", e))
    })?;

    let mut stderr = child.stderr.take().ok_or_else(|| {
        FileConverterError::Ffmpeg("Failed to open stderr pipe of FFmpeg".to_string())
    })?;

    // stderr is drained on a dedicated thread so the watchdog below can actually
    // fire; reading inline would block forever if FFmpeg stopped emitting output.
    let (line_tx, line_rx) = std::sync::mpsc::channel::<String>();
    let reader = std::thread::spawn(move || {
        let mut line_buf = Vec::new();
        let mut chunk = [0u8; 4096];
        loop {
            match stderr.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    for &b in &chunk[..n] {
                        if b == b'\r' || b == b'\n' {
                            if !line_buf.is_empty() {
                                if line_tx
                                    .send(String::from_utf8_lossy(&line_buf).into_owned())
                                    .is_err()
                                {
                                    return;
                                }
                                line_buf.clear();
                            }
                        } else {
                            line_buf.push(b);
                        }
                    }
                }
            }
        }
        if !line_buf.is_empty() {
            let _ = line_tx.send(String::from_utf8_lossy(&line_buf).into_owned());
        }
    });

    let start_time = std::time::Instant::now();
    let max_duration = Duration::from_secs(3600); // 1 hour maximum execution per pass

    let mut total_duration = Duration::ZERO;
    let mut recent_error_lines: Vec<String> = Vec::new();

    loop {
        if start_time.elapsed() > max_duration {
            let _ = child.kill();
            let _ = child.wait();
            let _ = reader.join();
            return Err(FileConverterError::Timeout(
                "FFmpeg process timed out (exceeded 1 hour)".to_string(),
            ));
        }

        match line_rx.recv_timeout(Duration::from_millis(500)) {
            Ok(line) => {
                // Parse duration to know the total length
                if total_duration.is_zero()
                    && let Some(caps) = DURATION_RE.captures(&line)
                {
                    total_duration = parse_ffmpeg_timestamp(&caps);
                    if !total_duration.is_zero() {
                        progress_callback(0.02, &pass.name);
                    }
                }

                // Parse time to compute progress percent
                if let Some(percent) = parse_ffmpeg_progress_line(&line, total_duration) {
                    progress_callback(percent, &pass.name);
                } else if !line.starts_with("size=") && !line.starts_with("frame=") {
                    let trimmed = line.trim();
                    if !trimmed.is_empty() && is_probable_ffmpeg_error(trimmed) {
                        if recent_error_lines.len() >= 8 {
                            recent_error_lines.remove(0);
                        }
                        recent_error_lines.push(trimmed.to_string());
                    }
                }
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                // No output for a while - check whether the process finished.
                match child.try_wait() {
                    Ok(Some(status)) => {
                        return finish_pass(
                            status,
                            &recent_error_lines,
                            &ffmpeg_path,
                            &pass.arguments,
                            &pass.name,
                        );
                    }
                    Ok(None) => {}
                    Err(_) => break,
                }
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }

    let _ = reader.join();
    let status = child.wait().map_err(|e| {
        FileConverterError::Ffmpeg(format!("Failed to wait for FFmpeg process: {:?}", e))
    })?;

    finish_pass(
        status,
        &recent_error_lines,
        &ffmpeg_path,
        &pass.arguments,
        &pass.name,
    )
}

fn parse_ffmpeg_timestamp(caps: &regex::Captures<'_>) -> Duration {
    let h: u64 = caps["h"].parse().unwrap_or(0);
    let m: u64 = caps["m"].parse().unwrap_or(0);
    let s: u64 = caps["s"].parse().unwrap_or(0);
    let ms: u64 = caps["ms"].parse().unwrap_or(0) * 10;
    Duration::from_secs(h * 3600 + m * 60 + s) + Duration::from_millis(ms)
}

fn is_probable_ffmpeg_error(line: &str) -> bool {
    line.contains("Error")
        || line.contains("Invalid")
        || line.contains("failed")
        || line.contains("Option")
        || line.contains("Exiting")
        || line.contains("not found")
        || line.contains("Could not")
        || line.contains("Unable")
}

fn finish_pass(
    status: std::process::ExitStatus,
    recent_error_lines: &[String],
    ffmpeg_path: &Path,
    arguments: &[String],
    pass_name: &str,
) -> Result<()> {
    if status.success() {
        return Ok(());
    }

    let error_msg = if !recent_error_lines.is_empty() {
        recent_error_lines.join(" | ")
    } else {
        format!("exit code: {:?}", status.code())
    };
    tracing::error!(path = %ffmpeg_path.display(), args = ?arguments, error = %error_msg, "ffmpeg pass failed");
    Err(FileConverterError::Ffmpeg(format!(
        "FFmpeg '{}' pass failed ({}): {}",
        pass_name,
        status
            .code()
            .map(|c| c.to_string())
            .unwrap_or_else(|| "terminated".to_string()),
        error_msg
    )))
}

fn parse_ffmpeg_progress_line(line: &str, total_duration: Duration) -> Option<f32> {
    if total_duration.is_zero() {
        return None;
    }
    let caps = PROGRESS_RE.captures(line)?;
    let current_time = parse_ffmpeg_timestamp(&caps);
    let percent = (current_time.as_secs_f64() / total_duration.as_secs_f64()) as f32;
    Some(percent.clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ffmpeg_progress_with_na_size_and_long_hours() {
        let total = Duration::from_secs(100 * 3600);
        assert!(DURATION_RE.is_match("  Duration: 100:00:00.00, start: 0.000000"));
        let p =
            parse_ffmpeg_progress_line("size=N/A time=50:00:00.00 bitrate=N/A speed= 4.2x", total)
                .expect("progress line with size=N/A should parse");
        assert!((p - 0.5).abs() < 1e-4, "expected ~0.5, got {p}");

        let p2 = parse_ffmpeg_progress_line(
            "frame= 120 fps=60 q=28.0 size= 256KiB time=25:00:00.00 bitrate=524kbits/s",
            total,
        )
        .expect("standard progress line should parse");
        assert!((p2 - 0.25).abs() < 1e-4, "expected ~0.25, got {p2}");

        assert_eq!(parse_ffmpeg_progress_line("frame=120", total), None);
        assert_eq!(
            parse_ffmpeg_progress_line("time=00:00:01.00", Duration::ZERO),
            None
        );
    }
}
