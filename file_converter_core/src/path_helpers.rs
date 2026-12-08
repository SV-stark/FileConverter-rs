use jiff::ZonedDateTime;
use regex::Regex;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static RE_DRIVE_LETTER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-zA-Z]:\\").expect("drive-letter pattern is a valid regex"));
static RE_VALID_PATH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?i)(?:\\\\[^\\/:*?<>|\r\n]+\\|[a-zA-Z]:\\|(?:[^\\/:*?<>|\r\n]+[\\/])+)?(?:[^\\/:*?<>|\r\n]+[\\/])*[^\\/:*?<>|\r\n]+$")
        .expect("valid-path pattern is a valid regex")
});
static RE_DATE_FMT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\(d:(?P<format>[^)]*)\)").expect("date-format pattern is a valid regex")
});

pub fn is_path_drive_letter_valid(path: &str) -> bool {
    RE_DRIVE_LETTER.is_match(path)
}

pub fn get_path_drive_letter(path: &str) -> Option<String> {
    RE_DRIVE_LETTER.find(path).map(|m| m.as_str().to_string())
}

/// Prevents Windows from allocating a visible console window when a GUI
/// process spawns a console child executable (such as `ffmpeg.exe`,
/// `powershell.exe`, or `typst.exe`).
pub fn hide_console_window(cmd: &mut std::process::Command) -> &mut std::process::Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// Locate an executable by scanning each directory in the `PATH` environment
/// variable (replaces the `which` crate with a lightweight, dependency-free
/// equivalent sufficient for our lookup needs).
pub fn find_in_path(exe_name: &str) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(exe_name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

pub fn is_path_valid(path: &str) -> bool {
    RE_VALID_PATH.is_match(path)
}

/// True when two path strings name the same file. Windows paths are compared
/// case-insensitively and with `/` and `\` treated alike.
pub fn is_same_path(a: &str, b: &str) -> bool {
    let normalize = |p: &str| {
        let p = p.replace('/', "\\");
        if cfg!(windows) { p.to_lowercase() } else { p }
    };
    normalize(a) == normalize(b)
}

pub fn generate_unique_path<P: AsRef<Path>>(path: P, blacklist: &[String]) -> PathBuf {
    let path = path.as_ref();
    let mut unique_path = path.to_path_buf();

    let parent = path.parent().unwrap_or_else(|| Path::new(""));
    let file_stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    let extension = path.extension().and_then(|s| s.to_str()).unwrap_or("");

    let ext_str = if extension.is_empty() {
        String::new()
    } else {
        format!(".{}", extension)
    };

    let mut index = 2;
    while unique_path.exists() || blacklist.iter().any(|b| Path::new(b) == unique_path) {
        let new_filename = format!("{} ({}){}", file_stem, index, ext_str);
        unique_path = parent.join(new_filename);
        index += 1;
    }

    unique_path
}

pub fn create_folders<P: AsRef<Path>>(file_path: P) -> bool {
    if let Some(parent) = file_path.as_ref().parent()
        && !parent.as_os_str().is_empty()
        && !parent.exists()
        && fs::create_dir_all(parent).is_err()
    {
        return false;
    }
    true
}

#[cfg(target_os = "windows")]
fn get_shell_folder(name: &str) -> Option<String> {
    use winreg::RegKey;
    use winreg::enums::HKEY_CURRENT_USER;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    if let Ok(key) =
        hkcu.open_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Shell Folders")
        && let Ok(val) = key.get_value::<String, _>(name)
    {
        return Some(val);
    }
    None
}

#[cfg(not(target_os = "windows"))]
fn get_shell_folder(_name: &str) -> Option<String> {
    None
}

pub fn get_special_folder_path(name: &str) -> String {
    let reg_name = match name {
        "documents" | "d" => "Personal",
        "music" | "m" => "My Music",
        "videos" | "v" => "My Video",
        "pictures" | "p" => "My Pictures",
        _ => "Personal",
    };

    if let Some(path) = get_shell_folder(reg_name) {
        let mut path = path;
        if !path.ends_with('\\') {
            path.push('\\');
        }
        path
    } else {
        // Fallback
        #[cfg(target_os = "windows")]
        {
            if let Ok(profile) = std::env::var("USERPROFILE") {
                let sub = match name {
                    "documents" | "d" => "Documents",
                    "music" | "m" => "Music",
                    "videos" | "v" => "Videos",
                    "pictures" | "p" => "Pictures",
                    _ => "Documents",
                };
                return format!("{}\\{}\\", profile, sub);
            }
        }
        String::from(".\\")
    }
}

const DAY_NAMES: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];
const MONTH_NAMES: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// Formats `now` with a .NET `DateTime.ToString(format)` pattern, as the C#
/// original does for the `(d:format)` template tag.
///
/// Supports every custom specifier (`d`..`dddd`, `M`..`MMMM`, `y`..`yyyyy`,
/// `h`/`hh`/`H`/`HH`, `m`/`mm`, `s`/`ss`, `f`../`F`.., `t`/`tt`, `z`..`zzz`,
/// `K`), quoted literals (`'...'`, `"..."`), `\` escapes, the `%` single-specifier
/// prefix, and the single-letter standard formats (`d`, `D`, `t`, `T`, `s`, ...)
/// using invariant-culture patterns. The previous implementation only rewrote a
/// handful of two-letter tokens, so `(d:yyyyMMdd-HHmm)` worked but `(d:d MMM)`,
/// `(d:dddd)` or `(d:'Week' ...)` produced garbage.
pub fn format_csharp_datetime(now: &ZonedDateTime, format: &str) -> String {
    // Standard (single character) formats, invariant culture.
    let expanded: Option<&str> = match format {
        "d" => Some("MM/dd/yyyy"),
        "D" => Some("dddd, dd MMMM yyyy"),
        "f" => Some("dddd, dd MMMM yyyy HH:mm"),
        "F" => Some("dddd, dd MMMM yyyy HH:mm:ss"),
        "g" => Some("MM/dd/yyyy HH:mm"),
        "G" => Some("MM/dd/yyyy HH:mm:ss"),
        "m" | "M" => Some("MMMM dd"),
        "s" => Some("yyyy'-'MM'-'dd'T'HH':'mm':'ss"),
        "t" => Some("HH:mm"),
        "T" => Some("HH:mm:ss"),
        "u" => Some("yyyy'-'MM'-'dd HH':'mm':'ss'Z'"),
        "y" | "Y" => Some("yyyy MMMM"),
        _ => None,
    };
    let format = expanded.unwrap_or(format);

    let chars: Vec<char> = format.chars().collect();
    let mut out = String::with_capacity(format.len() * 2);
    let mut i = 0;

    let year = i32::from(now.year());
    let month = now.month() as usize;
    let day = now.day();
    let hour = now.hour();
    let minute = now.minute();
    let second = now.second();
    let nanos = now.subsec_nanosecond().max(0) as u32;
    let weekday = now.weekday().to_monday_zero_offset() as usize;
    let offset_secs = now.offset().seconds();

    while i < chars.len() {
        let c = chars[i];
        // Length of the run of identical characters starting at `i`.
        let mut run = 1;
        while i + run < chars.len() && chars[i + run] == c {
            run += 1;
        }

        match c {
            'd' => {
                match run {
                    1 => out.push_str(&day.to_string()),
                    2 => out.push_str(&format!("{day:02}")),
                    3 => out.push_str(&DAY_NAMES[weekday][..3]),
                    _ => out.push_str(DAY_NAMES[weekday]),
                }
                i += run;
            }
            'M' => {
                match run {
                    1 => out.push_str(&month.to_string()),
                    2 => out.push_str(&format!("{month:02}")),
                    3 => out.push_str(&MONTH_NAMES[month - 1][..3]),
                    _ => out.push_str(MONTH_NAMES[month - 1]),
                }
                i += run;
            }
            'y' => {
                match run {
                    1 => out.push_str(&(year % 100).to_string()),
                    2 => out.push_str(&format!("{:02}", year % 100)),
                    n => out.push_str(&format!("{year:0n$}")),
                }
                i += run;
            }
            'h' => {
                let h12 = if hour % 12 == 0 { 12 } else { hour % 12 };
                if run == 1 {
                    out.push_str(&h12.to_string());
                } else {
                    out.push_str(&format!("{h12:02}"));
                }
                i += run;
            }
            'H' => {
                if run == 1 {
                    out.push_str(&hour.to_string());
                } else {
                    out.push_str(&format!("{hour:02}"));
                }
                i += run;
            }
            'm' => {
                if run == 1 {
                    out.push_str(&minute.to_string());
                } else {
                    out.push_str(&format!("{minute:02}"));
                }
                i += run;
            }
            's' => {
                if run == 1 {
                    out.push_str(&second.to_string());
                } else {
                    out.push_str(&format!("{second:02}"));
                }
                i += run;
            }
            'f' | 'F' => {
                let digits = run.min(7);
                let frac = format!("{:09}", nanos);
                let mut part = frac[..digits].to_string();
                if c == 'F' {
                    // `F` drops trailing zeros (and prints nothing for zero).
                    while part.ends_with('0') {
                        part.pop();
                    }
                }
                out.push_str(&part);
                i += run;
            }
            't' => {
                let designator = if hour < 12 { "AM" } else { "PM" };
                if run == 1 {
                    out.push_str(&designator[..1]);
                } else {
                    out.push_str(designator);
                }
                i += run;
            }
            'z' => {
                let sign = if offset_secs < 0 { '-' } else { '+' };
                let abs = offset_secs.unsigned_abs();
                let (oh, om) = (abs / 3600, (abs % 3600) / 60);
                match run {
                    1 => out.push_str(&format!("{sign}{oh}")),
                    2 => out.push_str(&format!("{sign}{oh:02}")),
                    _ => out.push_str(&format!("{sign}{oh:02}:{om:02}")),
                }
                i += run;
            }
            'K' => {
                let sign = if offset_secs < 0 { '-' } else { '+' };
                let abs = offset_secs.unsigned_abs();
                out.push_str(&format!("{sign}{:02}:{:02}", abs / 3600, (abs % 3600) / 60));
                i += 1;
            }
            'g' => {
                out.push_str("A.D.");
                i += run;
            }
            '\'' | '"' => {
                // Quoted literal: copy verbatim up to the matching quote.
                i += 1;
                while i < chars.len() && chars[i] != c {
                    if chars[i] == '\\' && i + 1 < chars.len() {
                        i += 1;
                    }
                    out.push(chars[i]);
                    i += 1;
                }
                i += 1; // closing quote
            }
            '\\' => {
                if i + 1 < chars.len() {
                    out.push(chars[i + 1]);
                }
                i += 2;
            }
            '%' => {
                // `%d` means "custom specifier d", not the standard format.
                i += 1;
            }
            _ => {
                out.push(c);
                i += 1;
            }
        }
    }

    out
}

pub fn generate_file_path_from_template(
    input_file_path: &str,
    output_extension: &str,
    output_file_path_template: &str,
    number_index: usize,
    number_max: usize,
) -> String {
    if input_file_path.is_empty() {
        return String::from("Invalid input file path.");
    }

    let path_buf = Path::new(input_file_path);
    let input_extension = path_buf.extension().and_then(|s| s.to_str()).unwrap_or("");

    // Path without extension - safe against multi-byte UTF-8
    let input_path_without_ext = if let Some(dot_idx) = input_file_path.rfind('.') {
        let last_slash = input_file_path.rfind(['/', '\\']).unwrap_or(0);
        if dot_idx > last_slash {
            &input_file_path[..dot_idx]
        } else {
            input_file_path
        }
    } else {
        input_file_path
    };

    let output_extension = output_extension.to_lowercase();

    if output_file_path_template.is_empty() {
        return format!("{}.{}", input_path_without_ext, output_extension);
    }

    let file_name = path_buf.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    let parent_directory = path_buf.parent().and_then(|p| p.to_str()).unwrap_or("");

    let mut parent_dir_with_slash = parent_directory.to_string();
    if !parent_dir_with_slash.is_empty()
        && !parent_dir_with_slash.ends_with('/')
        && !parent_dir_with_slash.ends_with('\\')
    {
        #[cfg(target_os = "windows")]
        parent_dir_with_slash.push('\\');
        #[cfg(not(target_os = "windows"))]
        parent_dir_with_slash.push('/');
    }

    // Split directory folders without heap allocation using SmallVec and memchr
    let mut folders: smallvec::SmallVec<[&str; 16]> = smallvec::SmallVec::new();
    let mut start = 0;
    let bytes = parent_directory.as_bytes();
    while start < bytes.len() {
        if let Some(pos) = memchr::memchr2(b'/', b'\\', &bytes[start..]) {
            let seg = &parent_directory[start..start + pos];
            if !seg.is_empty() {
                folders.push(seg);
            }
            start += pos + 1;
        } else {
            let seg = &parent_directory[start..];
            if !seg.is_empty() {
                folders.push(seg);
            }
            break;
        }
    }

    let mut output_path = output_file_path_template.to_string();

    // Standard replacements
    if output_path.contains("(path)") {
        output_path = output_path.replace("(path)", &parent_dir_with_slash);
    }
    if output_path.contains("(p)") {
        output_path = output_path.replace("(p)", &parent_dir_with_slash);
    }

    if output_path.contains("(filename)") {
        output_path = output_path.replace("(filename)", file_name);
    }
    if output_path.contains("(f)") {
        output_path = output_path.replace("(f)", file_name);
    }
    if output_path.contains("(F)") {
        output_path = output_path.replace("(F)", &file_name.to_uppercase());
    }

    if output_path.contains("(outputext)") {
        output_path = output_path.replace("(outputext)", &output_extension);
    }
    if output_path.contains("(o)") {
        output_path = output_path.replace("(o)", &output_extension);
    }
    if output_path.contains("(O)") {
        output_path = output_path.replace("(O)", &output_extension.to_uppercase());
    }

    if output_path.contains("(inputext)") {
        output_path = output_path.replace("(inputext)", input_extension);
    }
    if output_path.contains("(i)") {
        output_path = output_path.replace("(i)", input_extension);
    }
    if output_path.contains("(I)") {
        output_path = output_path.replace("(I)", &input_extension.to_uppercase());
    }

    // Special folder paths - only query registry if template requests them
    if output_path.contains("(p:") {
        if output_path.contains("(p:d)") || output_path.contains("(p:documents)") {
            let doc_path = get_special_folder_path("documents");
            output_path = output_path.replace("(p:d)", &doc_path);
            output_path = output_path.replace("(p:documents)", &doc_path);
        }
        if output_path.contains("(p:m)") || output_path.contains("(p:music)") {
            let music_path = get_special_folder_path("music");
            output_path = output_path.replace("(p:m)", &music_path);
            output_path = output_path.replace("(p:music)", &music_path);
        }
        if output_path.contains("(p:v)") || output_path.contains("(p:videos)") {
            let video_path = get_special_folder_path("videos");
            output_path = output_path.replace("(p:v)", &video_path);
            output_path = output_path.replace("(p:videos)", &video_path);
        }
        if output_path.contains("(p:p)") || output_path.contains("(p:pictures)") {
            let pic_path = get_special_folder_path("pictures");
            output_path = output_path.replace("(p:p)", &pic_path);
            output_path = output_path.replace("(p:pictures)", &pic_path);
        }
    }

    // Directory nesting placeholders (d0), (d1), etc.
    if output_path.contains("(d") || output_path.contains("(D") {
        let folder_len = folders.len();
        for (i, &val) in folders.iter().enumerate().take(folder_len) {
            let d_index = folder_len - i - 1;
            let tag = format!("(d{})", d_index);
            if output_path.contains(&tag) {
                output_path = output_path.replace(&tag, val);
            }
            let upper_tag = format!("(D{})", d_index);
            if output_path.contains(&upper_tag) {
                output_path = output_path.replace(&upper_tag, &val.to_uppercase());
            }
        }
    }

    // Number index / count
    if output_path.contains("(n:i)") {
        output_path = output_path.replace("(n:i)", &number_index.to_string());
    }
    if output_path.contains("(n:c)") {
        output_path = output_path.replace("(n:c)", &number_max.to_string());
    }

    // Date formatting (d:format)
    if output_path.contains("(d:") {
        let now = ZonedDateTime::now();
        output_path = RE_DATE_FMT
            .replace_all(&output_path, |caps: &regex::Captures| {
                format_csharp_datetime(&now, &caps["format"])
                    .replace('/', "-")
                    .replace(':', "'")
            })
            .to_string();
    }

    format!("{}.{}", output_path, output_extension)
}
