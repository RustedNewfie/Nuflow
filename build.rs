use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-env-changed=CARGO_PKG_VERSION");
    println!("cargo:rerun-if-env-changed=CARGO_PKG_VERSION_MAJOR");
    println!("cargo:rerun-if-env-changed=CARGO_PKG_VERSION_MINOR");
    println!("cargo:rerun-if-env-changed=CARGO_PKG_VERSION_PATCH");
    println!("cargo:rerun-if-env-changed=CARGO_PKG_VERSION_PRE");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    if let Err(err) = embed_windows_resources() {
        if env::var("NUFLOW_REQUIRE_WIN_RESOURCES").as_deref() == Ok("1") {
            panic!("Windows resource embedding failed: {err}");
        }
        println!("cargo:warning=Skipping Windows resource embedding: {err}");
    }
}

fn embed_windows_resources() -> Result<(), String> {
    let manifest_dir =
        PathBuf::from(env::var("CARGO_MANIFEST_DIR").map_err(|e| format!("manifest dir: {e}"))?);
    let out_dir = PathBuf::from(env::var("OUT_DIR").map_err(|e| format!("OUT_DIR: {e}"))?);
    let icon_path = manifest_dir.join("assets").join("icon.ico");
    if !icon_path.is_file() {
        return Err(format!("missing icon at {}", icon_path.display()));
    }

    let version = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.0.0".into());
    let major = env::var("CARGO_PKG_VERSION_MAJOR").unwrap_or_else(|_| "0".into());
    let minor = env::var("CARGO_PKG_VERSION_MINOR").unwrap_or_else(|_| "0".into());
    let patch = env::var("CARGO_PKG_VERSION_PATCH").unwrap_or_else(|_| "0".into());
    let pre = env::var("CARGO_PKG_VERSION_PRE").unwrap_or_default();
    let build_num: u32 = pre
        .split('.')
        .filter_map(|s| s.parse::<u32>().ok())
        .next()
        .unwrap_or(0);
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    let escape_rc_path = |path: &Path| {
        let normalized = path.to_string_lossy().replace('\\', "/");
        if target_env == "gnu" {
            normalized.replace('"', "\\\"")
        } else {
            normalized.replace('"', "\"\"")
        }
    };
    let icon_rc = escape_rc_path(&icon_path);

    let manifest_content = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
    <assemblyIdentity version="1.0.0.0" processorArchitecture="*" name="RustedNewfie.Nuflow" type="win32"/>
    <description>Nuflow - EPUB Optimizer</description>
    <dependency>
        <dependentAssembly>
            <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
        </dependentAssembly>
    </dependency>
    <application xmlns="urn:schemas-microsoft-com:asm.v3">
        <windowsSettings>
            <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
            <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2, PerMonitor</dpiAwareness>
            <longPathAware xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">true</longPathAware>
            <activeCodePage xmlns="http://schemas.microsoft.com/SMI/2019/WindowsSettings">UTF-8</activeCodePage>
        </windowsSettings>
    </application>
</assembly>
"#;
    let manifest_path = out_dir.join("nuflow.exe.manifest");
    fs::write(&manifest_path, manifest_content).map_err(|e| format!("write manifest: {e}"))?;
    let manifest_rc = escape_rc_path(&manifest_path);

    let rc_content = format!(
        r#"1 ICON "{icon_rc}"
1 24 "{manifest_rc}"

1 VERSIONINFO
FILEVERSION {major},{minor},{patch},{build_num}
PRODUCTVERSION {major},{minor},{patch},{build_num}
FILEFLAGSMASK 0x3fL
FILEFLAGS 0x0L
FILEOS 0x40004L
FILETYPE 0x1L
FILESUBTYPE 0x0L
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "040904B0"
        BEGIN
            VALUE "CompanyName", "RustedNewfie\0"
            VALUE "FileDescription", "Nuflow - EPUB Optimizer\0"
            VALUE "FileVersion", "{major}.{minor}.{patch}.{build_num}\0"
            VALUE "InternalName", "nuflow-epub-optimizer\0"
            VALUE "LegalCopyright", "MIT License - RustedNewfie\0"
            VALUE "OriginalFilename", "nuflow-epub-optimizer.exe\0"
            VALUE "ProductName", "Nuflow - EPUB Optimizer\0"
            VALUE "ProductVersion", "{version}\0"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x0409, 1200
    END
END
"#
    );

    let rc_path = out_dir.join("nuflow.rc");
    fs::write(&rc_path, rc_content).map_err(|e| format!("write nuflow.rc: {e}"))?;

    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();

    if target_env == "gnu" {
        let out_obj = out_dir.join("nuflow_res.o");
        let windres = find_in_path("windres")
            .or_else(|| find_in_path("windres.exe"))
            .ok_or_else(|| "windres not found in PATH".to_string())?;
        let status = Command::new(windres)
            .arg("-i")
            .arg(&rc_path)
            .arg("-o")
            .arg(&out_obj)
            .status()
            .map_err(|e| format!("run windres: {e}"))?;
        if !status.success() {
            return Err(format!("windres exited with {status}"));
        }
        println!(
            "cargo:rustc-link-arg-bin=nuflow-epub-optimizer={}",
            out_obj.display()
        );
        return Ok(());
    }

    let rc_exe = find_rc_exe(&target_arch)
        .ok_or_else(|| "rc.exe not found in PATH or Windows Kits".to_string())?;
    let out_res = out_dir.join("nuflow.res");
    let status = Command::new(rc_exe)
        .arg("/nologo")
        .arg("/fo")
        .arg(&out_res)
        .arg(&rc_path)
        .status()
        .map_err(|e| format!("run rc.exe: {e}"))?;
    if !status.success() {
        return Err(format!("rc.exe exited with {status}"));
    }
    println!(
        "cargo:rustc-link-arg-bin=nuflow-epub-optimizer={}",
        out_res.display()
    );
    Ok(())
}

fn find_in_path(exe: &str) -> Option<PathBuf> {
    let path_var = env::var_os("PATH")?;
    for dir in env::split_paths(&path_var) {
        let candidate = dir.join(exe);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn find_rc_exe(target_arch: &str) -> Option<PathBuf> {
    if let Some(p) = find_in_path("rc.exe") {
        return Some(p);
    }
    let sdk_arch = match target_arch {
        "aarch64" => "arm64",
        "x86" => "x86",
        _ => "x64",
    };
    for var in ["ProgramFiles(x86)", "ProgramFiles"] {
        let Some(root) = env::var_os(var) else {
            continue;
        };
        let bin_dir = Path::new(&root).join("Windows Kits").join("10").join("bin");
        let Ok(entries) = fs::read_dir(bin_dir) else {
            continue;
        };
        let mut versions: Vec<PathBuf> = entries
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.is_dir())
            .collect();
        versions.sort_by_key(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .map(|s| {
                    s.split('.')
                        .map(|part| part.parse::<u32>().unwrap_or(0))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        });
        versions.reverse();
        for ver_dir in versions {
            let candidate = ver_dir.join(sdk_arch).join("rc.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}
