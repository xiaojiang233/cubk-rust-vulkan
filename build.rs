use std::env;
use std::path::PathBuf;
use std::process::Command;

fn shader_compiler() -> PathBuf {
    if let Some(compiler) = env::var_os("GLSLC").filter(|path| !path.is_empty()) {
        return compiler.into();
    }
    let executable = format!("glslc{}", env::consts::EXE_SUFFIX);
    if let Some(sdk) = env::var_os("VULKAN_SDK").filter(|path| !path.is_empty()) {
        for directory in ["bin", "Bin"] {
            let compiler = PathBuf::from(&sdk).join(directory).join(&executable);
            if compiler.is_file() {
                return compiler;
            }
        }
    }
    executable.into()
}

fn main() {
    let glslc = shader_compiler();
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    println!("cargo:rerun-if-changed=build.rs");
    for variable in ["GLSLC", "VULKAN_SDK", "PATH"] {
        println!("cargo:rerun-if-env-changed={variable}");
    }
    for name in ["sprite.vert", "sprite.frag", "post.vert", "post.frag"] {
        let src = PathBuf::from("shaders").join(name);
        println!("cargo:rerun-if-changed={}", src.display());
        let dst = out.join(format!("{name}.spv"));
        let status = Command::new(&glslc)
            .arg(&src)
            .arg("-o")
            .arg(&dst)
            .status()
            .unwrap_or_else(|err| {
                panic!(
                    "Cannot run {}: {err}. Install glslc on PATH, set VULKAN_SDK, or set GLSLC to the compiler path.",
                    glslc.display()
                )
            });
        if !status.success() {
            panic!("glslc failed on {}", src.display());
        }
    }
}
