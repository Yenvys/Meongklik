//! Tanam ikon kucing ke file exe, supaya kelihatan di folder dan Desktop.

use std::{env, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=art/meongklik.rc");
    println!("cargo:rerun-if-changed=art/meongklik.ico");
    let object = env::var("OUT_DIR").expect("diisi cargo") + "/ikon.o";
    // windres satu paket dengan dlltool di WinLibs, yang memang sudah wajib.
    let status = Command::new("windres").args(["art/meongklik.rc", "-o", &object]).status();
    assert!(status.is_ok_and(|status| status.success()), "windres gagal. WinLibs sudah terpasang?");
    println!("cargo:rustc-link-arg-bins={object}");
}
