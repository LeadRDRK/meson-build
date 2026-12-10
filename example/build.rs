fn main() {
    let dst = meson_build::Config::new("library")
        .option("return_value", "123")
        .c_arg("-Wall")
        .compile();

    println!("cargo:rustc-link-search=native={}", dst.join("lib").display());
    println!("cargo:rustc-link-lib=static=mylib");
}