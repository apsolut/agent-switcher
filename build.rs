// Embeds the app icon into the Windows .exe (Start menu and taskbar show it). The icon is
// drawn by src/appicon.rs; nothing is downloaded.

include!("src/appicon.rs");

use std::path::{Path, PathBuf};

fn write_ico(path: &Path) -> bool {
    // A multi-size .ico: 16, 24, 32, 48, 64 and 256 pixels.
    let frames: Vec<image::codecs::ico::IcoFrame> = [16u32, 24, 32, 48, 64, 256]
        .iter()
        .filter_map(|&s| image::codecs::ico::IcoFrame::as_png(&icon_rgba(s), s, s, image::ExtendedColorType::Rgba8).ok())
        .collect();
    match std::fs::File::create(path) {
        Ok(f) => image::codecs::ico::IcoEncoder::new(f).encode_images(&frames).is_ok(),
        Err(_) => false,
    }
}

const RC: &str = r#"1 ICON "agent-switchyard.ico"
1 VERSIONINFO
FILEVERSION @MAJ@,@MIN@,@PAT@,0
PRODUCTVERSION @MAJ@,@MIN@,@PAT@,0
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904b0"
    BEGIN
      VALUE "FileDescription", "Agent Switchyard"
      VALUE "ProductName", "Agent Switchyard"
      VALUE "FileVersion", "@VER@"
      VALUE "ProductVersion", "@VER@"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
"#;

/// The resource script with the version from Cargo.toml (one source for the number).
fn rc_text() -> String {
    let v = std::env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.0.0".into());
    let n = |k: &str| std::env::var(k).unwrap_or_else(|_| "0".into());
    RC.replace("@VER@", &v)
        .replace("@MAJ@", &n("CARGO_PKG_VERSION_MAJOR"))
        .replace("@MIN@", &n("CARGO_PKG_VERSION_MINOR"))
        .replace("@PAT@", &n("CARGO_PKG_VERSION_PATCH"))
}

fn main() {
    println!("cargo:rerun-if-changed=src/appicon.rs");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=Cargo.toml");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let gnu = std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu");
    // MinGW's bin folder: AGENT_SWITCHYARD_MINGW_BIN, else a per-user WinLibs install.
    println!("cargo:rerun-if-env-changed=AGENT_SWITCHYARD_MINGW_BIN");
    let mingw_buf = std::env::var("AGENT_SWITCHYARD_MINGW_BIN").map(PathBuf::from).unwrap_or_else(|_| {
        PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_default()).join("Programs").join("winlibs-mingw").join("mingw64").join("bin")
    });
    let mingw = mingw_buf.as_path();
    if gnu && mingw.is_dir() {
        // MinGW's windres can't preprocess a folder whose path has spaces (this project's
        // does), so the resource is compiled in a temp folder and the object linked in.
        let work = std::env::temp_dir().join("agent-switchyard-res");
        let _ = std::fs::create_dir_all(&work);
        if !write_ico(&work.join("agent-switchyard.ico")) || std::fs::write(work.join("app.rc"), rc_text()).is_err() {
            println!("cargo:warning=could not write the icon; the .exe gets the default one");
            return;
        }
        let status = std::process::Command::new(mingw.join("windres.exe"))
            .current_dir(&work)
            .env("PATH", format!("{};{}", mingw.display(), std::env::var("PATH").unwrap_or_default()))
            .args(["-i", "app.rc", "-O", "coff", "-o", "app-res.o"])
            .status();
        match status {
            Ok(s) if s.success() => {
                let obj = out.join("app-res.o");
                if std::fs::copy(work.join("app-res.o"), &obj).is_ok() {
                    println!("cargo:rustc-link-arg-bins={}", obj.display());
                }
            }
            _ => println!("cargo:warning=icon resource not embedded (windres failed)"),
        }
        return;
    }
    // MSVC (or another setup): winresource does it.
    let ico = out.join("agent-switchyard.ico");
    if !write_ico(&ico) {
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon(ico.to_str().unwrap());
    res.set("ProductName", "Agent Switchyard");
    res.set("FileDescription", "Agent Switchyard");
    if let Err(e) = res.compile() {
        println!("cargo:warning=icon resource not embedded: {e}");
    }
}
