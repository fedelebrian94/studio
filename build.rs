use std::{env,fs,path::PathBuf};
fn main(){
 let profile=PathBuf::from(env::var_os("OUT_DIR").unwrap()).ancestors().find(|p|p.file_name().is_some_and(|n|n=="build")).and_then(|p|p.parent()).unwrap().to_owned();
 println!("cargo:rustc-link-search=native={}/vendor/rubberband",env::var("CARGO_MANIFEST_DIR").unwrap()); let dll="vendor/rubberband/rubberband.dll";
 println!("cargo:rerun-if-changed={dll}");
 for dir in [profile.clone(),profile.join("deps")] {fs::create_dir_all(&dir).unwrap();fs::copy(dll,dir.join("rubberband.dll")).unwrap();}

 if env::var("TARGET").unwrap()!="x86_64-pc-windows-gnu"{return}
 let home=env::var_os("CARGO_HOME").map(PathBuf::from).or_else(||env::var_os("USERPROFILE").map(|p|PathBuf::from(p).join(".cargo"))).unwrap();
 let out=PathBuf::from(env::var_os("OUT_DIR").unwrap());
 if let Ok(registries)=fs::read_dir(home.join("registry/src")){for registry in registries.flatten(){let lib=registry.path().join("winapi-x86_64-pc-windows-gnu-0.4.0/lib");for name in ["winmm","opengl32","shlwapi","gdi32","advapi32","shell32"]{let source=lib.join(format!("libwinapi_{name}.a"));if source.exists(){fs::copy(source,out.join(format!("lib{name}.a"))).unwrap();}}}}
 println!("cargo:rustc-link-search=native={}",out.display());
}
