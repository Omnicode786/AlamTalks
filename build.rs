//! Compiles translations and embeds the icon and version information in
//! Windows executables.

fn main() {
    println!("cargo:rerun-if-env-changed=ALAMTALK_GIT_SHA");
    fastframe_i18n::build::compile_catalogs("assets/i18n");

    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=packaging/windows/AlamTalk.ico");
        let mut resource = winresource::WindowsResource::new();
        resource
            .set_icon("packaging/windows/AlamTalk.ico")
            .set("ProductName", "Alam Talk")
            .set("FileDescription", "Alam Talk - Native Desktop Messaging")
            .set("OriginalFilename", "AlamTalk.exe")
            .set("InternalName", "AlamTalk");
        resource
            .compile()
            .expect("Alam Talk Windows icon and version resources must be embedded");
    }
}
