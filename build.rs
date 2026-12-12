// SPDX-License-Identifier: GPL-3.0-only
//! Build script: gives the Windows program its app icon, so Explorer and the
//! taskbar show the player's own icon rather than a generic one.

fn main() {
    println!("cargo:rerun-if-changed=windows/app/rabbit.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winres::WindowsResource::new();
        res.set_icon("windows/app/rabbit.ico");
        // the name Task Manager and the file's details show
        res.set("ProductName", "Leapy");
        res.set("FileDescription", "Leapy");
        // lets the graphics drivers see the two requests in main.rs
        println!("cargo:rustc-link-arg=/EXPORT:NvOptimusEnablement,DATA");
        println!("cargo:rustc-link-arg=/EXPORT:AmdPowerXpressRequestHighPerformance,DATA");
        res.compile().expect("the app icon could not be embedded in the program");
    }
}
