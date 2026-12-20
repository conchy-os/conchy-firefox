//! Exercise the real native host against isolated XDG directories.
use serde_json::Value;
use std::{
    fs,
    io::Read,
    process::{Command, Stdio},
    sync::mpsc,
    thread,
    time::Duration,
};

#[test]
fn replace_palette_and_wallpaper_without_restarting() {
    let dir = std::env::temp_dir().join(format!("conchy-firefox-test-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let palette = dir.join("zed/themes/conchy-wallpaper.json");
    let pointer = dir.join("conchy/wallpaper");
    for file in [&palette, &pointer] {
        fs::create_dir_all(file.parent().unwrap()).unwrap();
    }
    let publish = |color: &str| {
        let json = serde_json::json!({"themes":[{"style":{
        "text.accent":color,"background":"#0000009f","surface.background":"#111111bf",
        "text":"#efefef","border":"#333333","unrelated":"private"
        }}]});
        let tmp = palette.with_extension("tmp");
        fs::write(&tmp, json.to_string()).unwrap();
        fs::rename(tmp, &palette).unwrap();
    };
    publish("#ffbbcc");
    fs::write(&pointer, "missing").unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_conchy-firefox"))
        .env("XDG_CONFIG_HOME", &dir)
        .env("XDG_STATE_HOME", &dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut out = child.stdout.take().unwrap();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut size = [0; 4];
        while out.read_exact(&mut size).is_ok() {
            let n = u32::from_ne_bytes(size) as usize;
            assert!(n < 1024 * 1024);
            let mut data = vec![0; n];
            out.read_exact(&mut data).unwrap();
            tx.send(serde_json::from_slice::<Value>(&data).unwrap())
                .unwrap();
        }
    });
    let next = || rx.recv_timeout(Duration::from_secs(5)).unwrap();
    let first = next();
    assert_eq!(first["colors"]["bg"], "#000000");
    assert_eq!(first["colors"]["accent"], "#ffbbcc");
    assert!(!first.to_string().contains("private"));
    assert_eq!(next(), serde_json::json!({"wallpaper":null}));
    publish("#abc123");
    assert_eq!(next()["colors"]["accent"], "#abc123");
    let png = dir.join("wall.png");
    image::RgbImage::new(8, 8).save(&png).unwrap();
    fs::write(pointer, png.to_str().unwrap()).unwrap();
    assert!(
        next()["wallpaper"]
            .as_str()
            .unwrap()
            .starts_with("data:image/jpeg;base64,")
    );
    drop(child.stdin.take());
    assert!(child.wait().unwrap().success());
    fs::remove_dir_all(dir).unwrap();
}
