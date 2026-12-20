fn main() {
    // Unoptimized Play transitions run inside the native event callback.
    // Reserve extra main-thread stack on MSVC without increasing initial commit.
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc")
        && std::env::var("OPT_LEVEL").as_deref() == Ok("0")
    {
        println!("cargo:rustc-link-arg-bin=rockport-editor=/STACK:8388608");
    }
}
