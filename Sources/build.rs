// Quitter - ressources Win32 intégrées à la compilation
// Date : 01/01/2027
use std::{env,process::Command,path::PathBuf};
fn main(){
 if env::var("CARGO_CFG_TARGET_OS").as_deref()!=Ok("windows"){ return; }
 println!("cargo:rerun-if-changed=resources");
 let out=PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("app.o");
 assert!(Command::new("windres").current_dir("resources").args(["-O","coff","-DVER_MAJOR=3","-DVER_MINOR=0","-DVER_PATCH=0","icon.rc"]).arg(&out).status().unwrap().success());
 println!("cargo:rustc-link-arg={}",out.display());
}
