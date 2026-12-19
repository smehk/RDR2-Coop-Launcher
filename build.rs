// Icône et informations de version de l'exe, via windres (fourni par llvm-mingw).
fn main() {
    println!("cargo:rerun-if-changed=launcher.rc");
    println!("cargo:rerun-if-changed=assets/icon.ico");
    let out = format!("{}/launcher.o", std::env::var("OUT_DIR").unwrap());
    let ok = std::process::Command::new("windres")
        .args(["launcher.rc", "-O", "coff", "-o", &out])
        .status()
        .is_ok_and(|s| s.success());
    if ok {
        println!("cargo:rustc-link-arg-bins={out}");
    } else {
        println!("cargo:warning=windres introuvable : exe sans icône");
    }
}
