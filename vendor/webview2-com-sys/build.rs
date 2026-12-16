use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    println!("cargo:rerun-if-changed=x64/WebView2LoaderStatic.lib");
    println!("cargo:rerun-if-changed=msvc_shim.c");

    let src = manifest.join("x64").join("WebView2LoaderStatic.lib");
    // MinGW ld 按 lib 前缀搜索静态归档，额外生成 .a 名称的副本
    for name in ["libWebView2LoaderStatic.a", "WebView2LoaderStatic.lib"] {
        fs::copy(&src, out.join(name)).expect("复制 WebView2LoaderStatic.lib 失败");
    }
    println!("cargo:rustc-link-search=native={}", out.display());

    // MinGW 工具链链接 MSVC 静态库时需要补齐少量 MSVC 运行库符号
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
        let shim_src = manifest.join("msvc_shim.c");
        let shim_obj = out.join("msvc_shim.o");
        let status = Command::new("gcc")
            .arg("-O2")
            .arg("-c")
            .arg(&shim_src)
            .arg("-o")
            .arg(&shim_obj)
            .status()
            .expect("无法启动 gcc 编译 msvc_shim.c");
        assert!(status.success(), "编译 msvc_shim.c 失败");
        let shim_lib = out.join("libmsvc_shim.a");
        let status = Command::new("ar")
            .arg("rcs")
            .arg(&shim_lib)
            .arg(&shim_obj)
            .status()
            .expect("无法启动 ar 打包 msvc_shim");
        assert!(status.success(), "打包 libmsvc_shim.a 失败");
        println!("cargo:rustc-link-lib=static=msvc_shim");
    }
}
