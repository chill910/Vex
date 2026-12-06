use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn on_path(name: &str) -> Option<PathBuf> {
    env::var_os("PATH").and_then(|value| env::split_paths(&value).map(|dir| dir.join(name)).find(|path| path.is_file()))
}

fn microsoft_rc() -> Option<PathBuf> {
    if let Some(path) = on_path("rc.exe") { return Some(path); }
    let root = PathBuf::from(env::var_os("ProgramFiles(x86)")?).join("Windows Kits/10/bin");
    let mut versions: Vec<PathBuf> = fs::read_dir(root).ok()?.filter_map(Result::ok).map(|entry| entry.path()).collect();
    versions.sort();
    versions.into_iter().rev().map(|path| path.join("x64/rc.exe")).find(|path| path.is_file())
}

fn compiler_resource(env_kind: &str) -> Option<PathBuf> {
    if let Some(value) = env::var_os("VEX_RESOURCE_COMPILER") { return Some(PathBuf::from(value)); }
    if env_kind == "msvc" { microsoft_rc() }
    else { on_path("windres.exe").or_else(|| on_path("windres")).or_else(|| on_path("x86_64-w64-mingw32-windres")) }
}

fn main() {
    println!("cargo:rerun-if-changed=assets/vex_studio.ico");
    println!("cargo:rerun-if-env-changed=VEX_RESOURCE_COMPILER");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") { return; }
    let target_env = env::var("CARGO_CFG_TARGET_ENV").expect("environnement cible absent");
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("dossier de sortie absent"));
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("dossier du projet absent"));
    let icon = root.join("assets/vex_studio.ico");
    let resource = out.join("vex_studio.rc");
    let result = out.join(if target_env == "msvc" { "vex_studio.res" } else { "vex_studio.o" });
    let compiler = compiler_resource(&target_env).unwrap_or_else(|| panic!("compilateur de ressources Windows introuvable ; installez le SDK Windows ou windres"));
    let text = format!("1 ICON \"{}\"\r\n", icon.to_string_lossy().replace('\\', "/"));
    if target_env == "msvc" {
        let mut encoded = vec![0xff, 0xfe];
        for unit in text.encode_utf16() { encoded.extend_from_slice(&unit.to_le_bytes()); }
        fs::write(&resource, encoded).expect("écriture de la ressource impossible");
    } else { fs::write(&resource, text).expect("écriture de la ressource impossible"); }
    let mut command = Command::new(&compiler);
    if target_env == "msvc" { command.arg("/nologo").arg("/fo").arg(&result).arg(&resource); }
    else { command.arg("-i").arg(&resource).arg("-o").arg(&result).arg("-O").arg("coff"); }
    let output = command.current_dir(Path::new(&root)).output().unwrap_or_else(|e| panic!("lancement de {} impossible : {e}", compiler.display()));
    if !output.status.success() { panic!("compilation de l'icône impossible : {}{}",String::from_utf8_lossy(&output.stdout),String::from_utf8_lossy(&output.stderr)); }
    println!("cargo:rustc-link-arg-bin=vex_studio={}", result.display());
}
