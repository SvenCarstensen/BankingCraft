fn main() {
    println!("cargo:rerun-if-changed=src");
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=../Cargo.lock");
    println!("cargo:rerun-if-env-changed=SOURCE_DATE_EPOCH");
    let build_epoch = std::env::var("SOURCE_DATE_EPOCH")
        .map(|value| value.parse::<u64>().expect("SOURCE_DATE_EPOCH must be a Unix timestamp"))
        .unwrap_or_else(|_| std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH).expect("build clock precedes Unix epoch").as_secs());
    println!("cargo:rustc-env=BANKINGCRAFT_BUILD_EPOCH={build_epoch}");
    println!("cargo:rerun-if-changed=src/session_macos.m");
    println!("cargo:rerun-if-changed=src/notifications_macos.m");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        cc::Build::new().file("src/session_macos.m").file("src/notifications_macos.m").flag("-fobjc-arc").compile("bankingcraft_session");
        println!("cargo:rustc-link-lib=framework=AppKit");
        println!("cargo:rustc-link-lib=framework=Foundation");
        println!("cargo:rustc-link-lib=framework=UserNotifications");
    }
}
