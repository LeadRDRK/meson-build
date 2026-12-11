# meson-build

A build dependency for running the `meson` build tool to compile a native library.

Heavily inspired by the `cmake` crate, it determines the C/C++ build environment
via the `cc` crate and generates a corresponding machine file. Cross compiling
is also supported as the machine file will be used as a cross file.

The Meson executable is assumed to be `meson` unless the `MESON`
environment variable is set.

## Examples

```rust,no_run
// Builds the project in the directory located in `mylib`, installing it
// into $OUT_DIR
let dst = meson_build::compile("mylib");

println!("cargo:rustc-link-search=native={}", dst.display());
println!("cargo:rustc-link-lib=static=mylib");
```

```rust,no_run
use meson_build::Config;

let dst = Config::new("mylib")
    .option("value", "123")
    .c_arg("-Wall")
    .compile();
println!("cargo:rustc-link-search=native={}", dst.join("lib").display());
println!("cargo:rustc-link-lib=static=mylib");
```

## License

This project is licensed under either of

- Apache License, Version 2.0, ([LICENSE-APACHE](LICENSE-APACHE) or https://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or https://opensource.org/licenses/MIT)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in meson-build by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.