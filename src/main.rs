//! Read only the desktop's generated palette and wallpaper pointer. The browser
//! never chooses paths or commands. One process per connected Firefox profile.
use base64::{Engine, engine::general_purpose::STANDARD};
use image::{ImageReader, codecs::jpeg::JpegEncoder};
use inotify::{Inotify, WatchMask};
use serde_json::{Value, json};
use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

fn xdg(key: &str, fallback: &str) -> PathBuf {
    env::var_os(key)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| PathBuf::from(env::var_os("HOME").expect("HOME")).join(fallback))
}

fn rgb(s: &str) -> Option<&str> {
    (matches!(s.len(), 7 | 9)
        && s.starts_with('#')
        && s[1..].bytes().all(|b| b.is_ascii_hexdigit()))
    .then(|| &s[..7])
}

fn palette(text: &str) -> Option<Value> {
    let obj: Value = serde_json::from_str(text).ok()?;
    let style = obj.pointer("/themes/0/style")?;
    let read = |k: &str| rgb(style.get(k)?.as_str()?);
    Some(
        json!({"bg":read("background")?,"panel":read("surface.background")?,
        "fg":read("text")?,"accent":read("text.accent")?,"edge":read("border")?}),
    )
}

// Downsample once per wallpaper, remove metadata and fit the native messaging
// size limit even after base64 expansion. Never send a filename to the browser.
fn preview(path: &Path) -> Option<String> {
    let meta = fs::metadata(path).ok()?;
    if !path.is_absolute() || !meta.is_file() || meta.len() > 64 * 1024 * 1024 {
        return None;
    }
    let mut reader = ImageReader::open(path).ok()?.with_guessed_format().ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(10000);
    limits.max_image_height = Some(10000);
    limits.max_alloc = Some(256 * 1024 * 1024);
    reader.limits(limits);
    let im = reader.decode().ok()?;
    for (width, quality) in [(2880, 90), (2048, 80), (1280, 68), (800, 55)] {
        let thumb = if im.width() > width || im.height() > width {
            im.thumbnail(width, width)
        } else {
            im.clone()
        };
        let mut bytes = Vec::new();
        JpegEncoder::new_with_quality(&mut bytes, quality)
            .encode_image(&thumb.to_rgb8())
            .ok()?;
        if bytes.len() < 740_000 {
            return Some(format!("data:image/jpeg;base64,{}", STANDARD.encode(bytes)));
        }
    }
    None
}

fn frame(mut out: impl Write, value: &Value) -> io::Result<()> {
    let bytes = serde_json::to_vec(value)?;
    if bytes.len() >= 1024 * 1024 {
        return Err(io::Error::other("oversized message"));
    }
    out.write_all(&(bytes.len() as u32).to_ne_bytes())?;
    out.write_all(&bytes)?;
    out.flush()
}

fn run() -> io::Result<()> {
    let colors = xdg("XDG_CONFIG_HOME", ".config").join("zed/themes/conchy-wallpaper.json");
    let pointer = xdg("XDG_STATE_HOME", ".local/state").join("conchy/wallpaper");
    let mut watcher = Inotify::init()?;
    let watch = |file: &Path| -> io::Result<_> {
        let dir = file.parent().unwrap();
        fs::create_dir_all(dir)?;
        watcher.watches().add(
            dir,
            WatchMask::CLOSE_WRITE | WatchMask::MOVED_TO | WatchMask::DELETE,
        )
    };
    let palette_dir = watch(&colors)?;
    let wallpaper_dir = watch(&pointer)?;
    let mut data = [0; 8192];
    let mut changed = (true, true);
    let mut last = None;
    loop {
        if changed.0
            && let Some(v) = fs::read_to_string(&colors).ok().and_then(|s| palette(&s))
            && last.as_ref() != Some(&v)
        {
            frame(io::stdout().lock(), &json!({"colors":v}))?;
            last = Some(v);
        }
        if changed.1 {
            let path = fs::read_to_string(&pointer)
                .unwrap_or_else(|_| "/usr/share/backgrounds/conchy/Vigil.png".into());
            frame(
                io::stdout().lock(),
                &json!({"wallpaper":preview(Path::new(path.trim()))}),
            )?;
        }
        changed = (false, false);
        for event in watcher.read_events_blocking(&mut data)? {
            changed.0 |= event.wd == palette_dir && event.name == colors.file_name();
            changed.1 |= event.wd == wallpaper_dir && event.name == pointer.file_name();
        }
    }
}

fn main() -> io::Result<()> {
    std::thread::spawn(|| {
        let _ = io::copy(&mut io::stdin().lock(), &mut io::sink());
        std::process::exit(0);
    });
    run()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_rgb() {
        assert_eq!(rgb("#0123459f"), Some("#012345"));
        for bad in ["#abc", "red", "#ffXXff", "#123456zz", "💥💥x"] {
            assert_eq!(rgb(bad), None);
        }
    }
    #[test]
    fn native_frame() {
        let mut data = Vec::new();
        frame(&mut data, &json!({"text":"тест"})).unwrap();
        assert_eq!(
            u32::from_ne_bytes(data[..4].try_into().unwrap()) as usize,
            data.len() - 4
        );
        assert!(frame(Vec::new(), &json!("x".repeat(1024 * 1024))).is_err());
    }
    #[test]
    fn rejects_missing_or_relative() {
        assert!(palette("{}").is_none());
        assert!(preview(Path::new("Cargo.toml")).is_none());
        assert!(preview(Path::new("/dev/zero")).is_none());
    }
}
