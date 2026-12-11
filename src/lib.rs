#![doc = include_str!("../README.md")]

use std::{collections::HashMap, env, ffi::OsString, fs::File, io::{BufWriter, Write}, path::{Path, PathBuf}, process::Command};

/// Programming languages supported by Meson.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Language {
    C,
    Cpp,
    Cs,
    Cuda,
    D,
    Fortran,
    Java,
    ObjC,
    ObjCpp,
    Rust,
    Vala,
    Cython,
    Nasm,
    Masm,
    LinearAsm
}

impl Language {
    /// Args option name: `<lang>_args`
    pub fn args_option(&self) -> &'static str {
        match self {
            Language::C => "c_args",
            Language::Cpp => "cpp_args",
            Language::Cs => "cs_args",
            Language::Cuda => "cuda_args",
            Language::D => "d_args",
            Language::Fortran => "fortran_args",
            Language::Java => "java_args",
            Language::ObjC => "objc_args",
            Language::ObjCpp => "objcpp_args",
            Language::Rust => "rust_args",
            Language::Vala => "vala_args",
            Language::Cython => "cython_args",
            Language::Nasm => "nasm_args",
            Language::Masm => "masm_args",
            Language::LinearAsm => "linearasm_args",
        }
    }

    /// Link args option name: `<lang>_link_args`
    pub fn link_args_option(&self) -> Option<&'static str> {
        Some(match self {
            Language::C => "c_link_args",
            Language::Cpp => "cpp_link_args",
            Language::Cs => "cs_link_args",
            Language::Cuda => "cuda_link_args",
            Language::D => "d_link_args",
            Language::Fortran => "fortran_link_args",
            Language::Java => "java_link_args",
            Language::ObjC => "objc_link_args",
            Language::ObjCpp => "objcpp_link_args",
            Language::Rust => "rust_link_args",
            Language::Vala => "vala_link_args",
            Language::Cython => "cython_link_args",
            _ => return None
        })
    }
}

impl From<&str> for Language {
    fn from(value: &str) -> Self {
        match value {
            "c" => Language::C,
            "cpp" => Language::Cpp,
            "cs" => Language::Cs,
            "cuda" => Language::Cuda,
            "d" => Language::D,
            "fortran" => Language::Fortran,
            "java" => Language::Java,
            "objc" => Language::ObjC,
            "objcpp" => Language::ObjCpp,
            "rust" => Language::Rust,
            "vala" => Language::Vala,
            "cython" => Language::Cython,
            "nasm" => Language::Nasm,
            "masm" => Language::Masm,
            "linearasm" => Language::LinearAsm,
            _ => panic!("Invalid language name: {value}")
        }
    }
}

impl From<String> for Language {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

macro_rules! lang_aliases {
    ($lang:ident, $lang_name:literal, $arg_alias:ident, $args_alias:ident, $link_arg_alias:ident, $link_args_alias:ident) => {
        #[doc = concat!("Add a custom flag to pass down to the ", $lang_name, " compiler.")]
        pub fn $arg_alias(&mut self, arg: impl Into<OsString>) -> &mut Config {
            self.lang_arg(Language::$lang, arg)
        }

        #[doc = concat!("Add custom flags to pass down to the ", $lang_name, " compiler.")]
        pub fn $args_alias(&mut self, args: impl IntoIterator<Item = impl Into<OsString>>) -> &mut Config {
            self.lang_args(Language::$lang, args)
        }

        #[doc = concat!("Add a custom flag to pass down to the ", $lang_name, " linker.")]
        pub fn $link_arg_alias(&mut self, arg: impl Into<OsString>) -> &mut Config {
            self.lang_link_arg(Language::$lang, arg)
        }

        #[doc = concat!("Add custom flags to pass down to the ", $lang_name, " linker.")]
        pub fn $link_args_alias(&mut self, args: impl IntoIterator<Item = impl Into<OsString>>) -> &mut Config {
            self.lang_link_args(Language::$lang, args)
        }
    };
}

/// Builder style configuration for a pending Meson build.
#[derive(Debug, Clone)]
pub struct Config {
    path: PathBuf,
    lang_args_options: HashMap<&'static str, Vec<OsString>>,
    install: bool,
    install_tags: Vec<String>,
    always_configure: bool,
    setup_args: Vec<OsString>,
    compile_args: Vec<OsString>,
    env: Vec<(OsString, OsString)>,
    c_cfg: Option<cc::Build>,
    cpp_cfg: Option<cc::Build>,
    cpu: Option<String>,
    out_dir: Option<PathBuf>,
    build_dir: Option<PathBuf>,
    install_dir: Option<PathBuf>,
    no_default_flags: bool,
    build_type: Option<OsString>,
    debug: Option<bool>,
    optimization: Option<String>,
    target: Option<String>,
    host: Option<String>,
    binaries: Vec<String>
}

impl Config {
    /// Creates a new blank set of configuration to build the project at the specified path.
    pub fn new(path: impl AsRef<Path>) -> Self {
        Config {
            path: std::env::current_dir().unwrap().join(path),
            lang_args_options: HashMap::new(),
            install: true,
            install_tags: Vec::new(),
            always_configure: true,
            setup_args: Vec::new(),
            compile_args: Vec::new(),
            env: Vec::new(),
            c_cfg: None,
            cpp_cfg: None,
            cpu: None,
            out_dir: None,
            build_dir: None,
            install_dir: None,
            no_default_flags: false,
            build_type: None,
            debug: None,
            optimization: None,
            target: None,
            host: None,
            binaries: Vec::new()
        }
    }

    /// Add a custom flag to pass down to the language's compiler.
    /// 
    /// The language can also be passed as a string: `lang_arg("c", "-Wall")`
    pub fn lang_arg(&mut self, language: impl Into<Language>, arg: impl Into<OsString>) -> &mut Config {
        self.lang_args_options
            .entry(language.into().args_option())
            .or_default()
            .push(arg.into());
        self
    }

    /// Add custom flags to pass down to the language's compiler.
    /// 
    /// The language can also be passed as a string: `lang_args("c", ["-Wall"])`
    pub fn lang_args<L, P, I>(&mut self, language: L, args: I) -> &mut Config
    where
        L: Into<Language>,
        P: Into<OsString>,
        I: IntoIterator<Item = P>
    {
        self.lang_args_options
            .entry(language.into().args_option())
            .or_default()
            .extend(args.into_iter().map(Into::into));
        self
    }

    /// Add a custom flag to pass down to the language's linker.
    /// 
    /// The language can also be passed as a string: `lang_link_arg("c", "-lpng")`
    pub fn lang_link_arg(&mut self, language: impl Into<Language>, arg: impl Into<OsString>) -> &mut Config {
        self.lang_args_options
            .entry(language.into().link_args_option().expect("language does not support link args"))
            .or_default()
            .push(arg.into());
        self
    }

    /// Add custom flags to pass down to the language's linker.
    /// 
    /// The language can also be passed as a string: `lang_link_args("c", ["-lpng"])`
    pub fn lang_link_args<L, P, I>(&mut self, language: L, args: I) -> &mut Config
    where
        L: Into<Language>,
        P: Into<OsString>,
        I: IntoIterator<Item = P>
    {
        self.lang_args_options
            .entry(language.into().link_args_option().expect("language does not support link args"))
            .or_default()
            .extend(args.into_iter().map(Into::into));
        self
    }

    lang_aliases!(C, "C", c_arg, c_args, c_link_arg, c_link_args);
    lang_aliases!(Cpp, "C++", cpp_arg, cpp_args, cpp_link_arg, cpp_link_args);

    /// Add a new `-D` flag to pass to Meson during the setup step.
    pub fn option(&mut self, option: impl AsRef<str>, value: impl AsRef<str>) -> &mut Config {
        self.setup_args.push(format!("-D{}={}", option.as_ref(), value.as_ref()).into());
        self
    }

    /// Run `meson install` as the final step, otherwise finish after compiling.
    /// 
    /// Enabled by default.
    pub fn install(&mut self, install: bool) -> &mut Config {
        self.install = install;
        self
    }

    /// Install only targets having one of the given tags.
    pub fn install_tag(&mut self, tag: impl Into<String>) -> &mut Config {
        self.install_tags.push(tag.into());
        self
    }

    /// Force Meson to always reconfigure before compiling.
    /// 
    /// This is enabled by default. In some cases, when you have a big project,
    /// you can disable subsequents runs of Meson to make `cargo build` faster.
    pub fn always_configure(&mut self, always_configure: bool) -> &mut Config {
        self.always_configure = always_configure;
        self
    }

    /// Add a custom flag to pass to Meson during the setup step.
    pub fn setup_arg(&mut self, arg: impl Into<OsString>) -> &mut Config {
        self.setup_args.push(arg.into());
        self
    }

    /// Add a custom flag to pass to Meson during the compile step.
    pub fn compile_arg(&mut self, arg: impl Into<OsString>) -> &mut Config {
        self.compile_args.push(arg.into());
        self
    }

    /// Add custom flags to pass to Meson during the setup step.
    pub fn setup_args(&mut self, args: impl IntoIterator<Item = impl Into<OsString>>) -> &mut Config {
        self.setup_args.extend(args.into_iter().map(Into::into));
        self
    }

    /// Add custom flags to pass to Meson during the compile step.
    pub fn compile_args(&mut self, args: impl IntoIterator<Item = impl Into<OsString>>) -> &mut Config {
        self.compile_args.extend(args.into_iter().map(Into::into));
        self
    }

    /// Configure an environment variable for the `meson` process in the setup step.
    pub fn env(&mut self, key: impl Into<OsString>, value: impl Into<OsString>) -> &mut Config {
        self.env.push((key.into(), value.into()));
        self
    }

    /// Initializes the C build configuration.
    pub fn init_c_cfg(&mut self, c_cfg: cc::Build) -> &mut Config {
        self.c_cfg = Some(c_cfg);
        self
    }

    /// Initializes the C++ build configuration.
    pub fn init_cpp_cfg(&mut self, cpp_cfg: cc::Build) -> &mut Config {
        self.cpp_cfg = Some(cpp_cfg);
        self
    }

    /// The `cpu` value in the cross file's `[host_machine]` section, which is only present when
    /// cross compiling.
    /// 
    /// Meson itself does not read this value, however the build script might make use of it.
    /// By default, this is set to the first part of the target triple.
    pub fn cpu(&mut self, cpu: impl Into<String>) -> &mut Config {
        self.cpu = Some(cpu.into());
        self
    }

    /// Set the output directory for this compilation, which may contain the build directory and
    /// any other intermediate files.
    /// 
    /// Defaults to the `OUT_DIR` environment variable.
    pub fn out_dir(&mut self, out_dir: impl Into<PathBuf>) -> &mut Config {
        self.out_dir = Some(out_dir.into());
        self
    }

    /// Set the build directory for this compilation.
    /// 
    /// If the path is not absolute, it will be relative to `out_dir`. Defaults to `./build`
    pub fn build_dir(&mut self, build_dir: impl Into<PathBuf>) -> &mut Config {
        self.build_dir = Some(build_dir.into());
        self
    }

    /// Set the install directory for this compilation.
    /// 
    /// If the path is not absolute, it will be relative to `out_dir`. Defaults to the `out_dir` path.
    pub fn install_dir(&mut self, install_dir: impl Into<PathBuf>) -> &mut Config {
        self.install_dir = Some(install_dir.into());
        self
    }

    /// Disables the generation of default compiler flags. The default compiler
    /// flags may cause conflicts in some cross compiling scenarios.
    pub fn no_default_flags(&mut self, no_default_flags: bool) -> &mut Config {
        self.no_default_flags = no_default_flags;
        self
    }

    /// Build type to use.
    /// 
    /// By default, the build type will be `custom` because the `debug` and `optimization` options
    /// are set independently. If this is set, `debug` and `optimization` will be ignored.
    pub fn build_type(&mut self, build_type: impl Into<OsString>) -> &mut Config {
        self.build_type = Some(build_type.into());
        self
    }

    /// Enable debug symbols.
    /// 
    /// This is inferred from `$PROFILE` by default.
    pub fn debug(&mut self, debug: bool) -> &mut Config {
        self.debug = Some(debug);
        self
    }

    /// Optimization level. Should be one of `0`, `g`, `1`, `2`, `3` or `s`.
    /// 
    /// This is inferred from `$OPT_LEVEL` by default.
    pub fn optimization(&mut self, optimization: impl Into<String>) -> &mut Config {
        self.optimization = Some(optimization.into());
        self
    }

    /// Set the target triple for this compilation.
    ///
    /// This is automatically scraped from `$TARGET` which is set for Cargo
    /// build scripts so it's not necessary to call this from a build script.
    pub fn target(&mut self, target: impl Into<String>) -> &mut Config {
        self.target = Some(target.into());
        self
    }

    /// Set the host triple for this compilation.
    ///
    /// This is automatically scraped from `$HOST` which is set for Cargo
    /// build scripts so it's not necessary to call this from a build script.
    pub fn host(&mut self, host: impl Into<String>) -> &mut Config {
        self.host = Some(host.into());
        self
    }

    /// Add a program to the machine file's `[binaries]` section.
    pub fn program(&mut self, program: impl AsRef<str>, path: impl AsRef<str>) -> &mut Config {
        let entry = format!("{} = '{}'", program.as_ref(), escape_string(path));
        self.binaries.push(entry);
        self
    }

    /// Add a program to the machine file's `[binaries]` section as an array of strings
    /// containing the program path and arguments: `['program_path', 'arg1', 'arg2', ...]`
    pub fn program_args(
        &mut self,
        program: impl AsRef<str>,
        array: impl IntoIterator<Item = impl AsRef<str>>
    ) -> &mut Config {
        let entry = format!("{} = {}", program.as_ref(), string_array(array));
        self.binaries.push(entry);
        self
    }

    /// Run this configuration, compiling the library with all the configured options.
    ///
    /// This will run both the build system generator command as well as the command
    /// to build the library, then install it (if `install` is enabled).
    /// Returns the install directory (by default this is the `$OUT_DIR`).
    pub fn compile(&self) -> PathBuf {
        let out_dir = self.out_dir.clone().unwrap_or_else(|| PathBuf::from(env::var("OUT_DIR").unwrap()));
        let build_dir = out_dir.join(self.build_dir.as_deref().unwrap_or_else(|| Path::new("build")));
        let install_dir = out_dir.join(self.install_dir.as_deref().unwrap_or_else(|| Path::new("")));

        std::fs::create_dir_all(&out_dir).unwrap();
        std::fs::create_dir_all(&build_dir).unwrap();
        std::fs::create_dir_all(&install_dir).unwrap();

        let meson = env::var("MESON").unwrap_or_else(|_| "meson".to_owned());
        let is_configured = || Command::new(&meson)
            .arg("introspect")
            .arg("--projectinfo")
            .arg(&build_dir)
            .status()
            .is_ok_and(|status| status.success());

        // Setup
        if self.always_configure || !is_configured() {
            let mut command = Command::new(&meson);
            command.arg("setup");

            for (key, value) in self.env.iter() {
                command.env(key, value);
            }

            if self.always_configure {
                command.arg("--reconfigure");
            }

            // Read compilation environment from cc
            let target = self.get_target();
            let host = self.get_host();
            let optimization = self.get_optimization();
            let debug = self.get_debug();
            let mut c_cfg = self.c_cfg.clone().unwrap_or_default();
            c_cfg
                .cargo_metadata(false)
                .cpp(false)
                .opt_level_str(optimization)
                .debug(debug)
                .warnings(false)
                .host(&host)
                .target(&target)
                .no_default_flags(self.no_default_flags);
            let mut cpp_cfg = self.cpp_cfg.clone().unwrap_or_default();
            cpp_cfg
                .cargo_metadata(false)
                .cpp(true)
                .opt_level_str(optimization)
                .debug(debug)
                .warnings(false)
                .host(&host)
                .target(&target)
                .no_default_flags(self.no_default_flags);
            let c_compiler = c_cfg.get_compiler();
            let cpp_compiler = cpp_cfg.get_compiler();
            let ar = c_cfg.get_archiver();

            // Generate the machine file
            let machine_file_path = out_dir.join(format!("{target}.ini"));
            {
                let mut machine_file = BufWriter::new(File::create(&machine_file_path).unwrap());
                let cfg = rustc_cfg::Cfg::of(&target).unwrap();

                fn string_option(mut w: impl Write, option: &str, value: impl AsRef<str>) {
                    writeln!(w, "{} = '{}'", option, escape_string(value)).unwrap();
                }

                writeln!(machine_file, "[binaries]").unwrap();
                string_option(&mut machine_file, "c", c_compiler.path().to_string_lossy());
                string_option(&mut machine_file, "cpp", cpp_compiler.path().to_string_lossy());
                string_option(&mut machine_file, "ar", ar.get_program().to_string_lossy());
                for entry in self.binaries.iter() {
                    writeln!(machine_file, "{entry}").unwrap();
                }

                writeln!(machine_file, "\n[built-in options]").unwrap();
                writeln!(machine_file, "default_library = 'static'").unwrap();
                // Compiler args should be included here too but... see meson issue #15573

                if target == host {
                    command
                        .arg("--native-file")
                        .arg(&machine_file_path);
                }
                else {
                    let is_ohos = cfg.target_env == "ohos";
                    // rust thinks harmony is linux, meson thinks it's android
                    let system = if is_ohos { "android" } else { meson_system(&cfg.target_os) };
                    let subsystem = if is_ohos { "ohos" } else { meson_subsystem(&cfg.target_os) };
                    let kernel = meson_kernel(&cfg.target_os);
                    let cpu_family = meson_cpu_family(&cfg.target_arch);
                    let cpu = self.cpu
                        .as_deref()
                        .unwrap_or_else(||
                            &target[..target.find('-').expect("invalid target triple")]
                        );

                    writeln!(machine_file, "\n[host_machine]").unwrap();
                    string_option(&mut machine_file, "system", system);
                    string_option(&mut machine_file, "subsystem", subsystem);
                    string_option(&mut machine_file, "kernel", kernel);
                    string_option(&mut machine_file, "cpu_family", cpu_family);
                    string_option(&mut machine_file, "cpu", cpu);
                    string_option(&mut machine_file, "endian", &cfg.target_endian);

                    command
                        .arg("--cross-file")
                        .arg(&machine_file_path);
                }
            }

            fn lang_args(compiler: &cc::Tool, args_option: Option<Vec<OsString>>) -> String {
                string_array(compiler
                    .args()
                    .into_iter()
                    .chain(args_option.iter().flatten())
                    .map(|s| s.to_string_lossy())
                )
            }

            let mut lang_args_options = self.lang_args_options.clone();
            let c_args = lang_args(&c_compiler, lang_args_options.remove("c_args"));
            let cpp_args = lang_args(&cpp_compiler, lang_args_options.remove("cpp_args"));

            command
                .arg(format!("-Dc_args={c_args}"))
                .arg(format!("-Dcpp_args={cpp_args}"));

            for (option, lang_args) in lang_args_options.iter() {
                let args_array = string_array(lang_args
                    .into_iter()
                    .map(|arg| arg.to_string_lossy())
                );
                command.arg(format!("-D{option}={args_array}"));
            }

            command.arg("--buildtype");
            if let Some(build_type) = self.build_type.as_ref() {
                command.arg(build_type);
            }
            else {
                // Older versions of meson will not change the optimization and debug options
                // if buildtype isn't explicitly set to custom
                command
                    .arg("custom")
                    .arg("--optimization")
                    .arg(self.get_optimization());

                if self.get_debug() {
                    command.arg("--debug");
                }
            }

            for arg in self.setup_args.iter() {
                command.arg(arg);
            }

            command
                .arg("--prefix").arg(&install_dir)
                .arg(&build_dir)
                .arg(&self.path);

            run(&mut command, "meson");
        }
        else {
            println!("Meson project was already configured. Skipping setup step.");
        }

        // Compile
        {
            let mut command = Command::new(&meson);
            command.arg("compile");

            for arg in self.compile_args.iter() {
                command.arg(arg);
            }

            command
                .arg("-C")
                .arg(&build_dir);

            run(&mut command, "meson");
        }

        // Install
        if self.install {
            let mut command = Command::new(&meson);
            command.arg("install");

            if !self.install_tags.is_empty() {
                command
                    .arg("--tags")
                    .arg(self.install_tags.join(","));
            }

            command
                .arg("-C")
                .arg(&build_dir);

            run(&mut command, "meson");
        }

        println!("cargo:root={}", install_dir.display());
        install_dir
    }

    /// Whether debug symbols are enabled. If not explicitly set, this will be inferred from
    /// Rust’s compilation profile.
    /// 
    /// - if `PROFILE=debug` then enable debug symbols
    /// - otherwise disable debug symbols
    pub fn get_debug(&self) -> bool {
        if let Some(debug) = self.debug {
            debug
        }
        else {
            match &env::var("PROFILE").unwrap()[..] {
                "debug" => true,
                "release" | "bench" => false,
                unknown => {
                    eprintln!(
                        "Warning: unknown Rust profile={}; defaulting to a non-debug build.",
                        unknown
                    );
                    false
                }
            }
        }
    }

    /// Return explicitly set optimization level or infer it from `$OPT_LEVEL`.
    pub fn get_optimization(&self) -> &str {
        if let Some(optimization) = self.optimization.as_deref() {
            optimization
        }
        else {
            match &env::var("OPT_LEVEL").unwrap()[..] {
                "0" => "0",
                "1" => "1",
                "2" => "2",
                "3" => "3",
                "s" => "s",
                "z" => "z",
                unknown => {
                    let default_opt_level = if self.get_debug() { "0" } else { "3" };
                    eprintln!(
                        "Warning: unknown Rust opt-level={}; defaulting to optimization={}",
                        unknown, default_opt_level
                    );
                    default_opt_level
                }
            }
        }
    }

    /// Return explicitly set target triple or fetch it from `$TARGET`.
    pub fn get_target(&self) -> String {
        self.target.clone().unwrap_or_else(|| env::var("TARGET").unwrap())
    }

    /// Return explicitly set host triple or fetch it from `$HOST`.
    pub fn get_host(&self) -> String {
        self.host.clone().unwrap_or_else(|| env::var("HOST").unwrap())
    }
}

fn escape_string(s: impl AsRef<str>) -> String {
    s.as_ref()
        .chars()
        .map(|c| String::from(match c {
            '\\' => "\\\\",
            '\'' => "\\'",
            '\n' => "\\n",
            '\r' => "\\r",
            _ => return String::from(c)
        }))
        .collect()
}

fn string_array(strings: impl IntoIterator<Item = impl AsRef<str>>) -> String {
    let mut array = "[".to_owned();
    for s in strings {
        if array.len() != 1 {
            array += ", ";
        }
        array += &format!("'{}'", escape_string(s));
    }
    array += "]";
    array
}

fn meson_system(rust_os: &str) -> &str {
    match rust_os {
        "android" | "cygwin" | "dragonfly" | "emscripten" | "freebsd" | "haiku" | "linux"
            | "netbsd" | "openbsd" | "windows" | "fuchsia" | "aix" | "qnx" => rust_os,
        "ios" | "macos" | "visionos" | "tvos" | "watchos" => "darwin",
        "hurd" => "gnu",
        "illumos" | "solaris" => "sunos",
        _ => panic!("target os cannot be mapped to a meson system name: {rust_os}")
    }
}

fn meson_subsystem(rust_os: &str) -> &str {
    match rust_os {
        "ios" | "macos" | "visionos" | "tvos" | "watchos" => rust_os,
        _ => meson_system(rust_os)
    }
}

fn meson_kernel(rust_os: &str) -> &str {
    match rust_os {
        "dragonfly" | "freebsd" | "netbsd" | "openbsd" | "linux" | "haiku" | "fuchsia"
            | "aix" | "illumos" | "solaris" => rust_os,
        "android" => "linux",
        "ios" | "macos" | "visionos" | "tvos" | "watchos" => "xnu",
        "hurd" => "gnu",
        "windows" | "cygwin" => "nt",
        "qnx" => "neutrino",
        _ => "none"
    }
}

fn meson_cpu_family(rust_arch: &str) -> &str {
    match rust_arch {
        "aarch64" | "arm" | "avr" | "csky" | "loongarch64" | "m68k" | "mips" | "mips64" | "msp430"
            | "riscv32" | "riscv64" | "s390x" | "sparc" | "sparc64" | "wasm32" | "wasm64"
            | "x86" | "x86_64" => rust_arch,
        "mips32r6" => "mips",
        "mips64r6" => "mips64",
        "powerpc" => "ppc",
        "powerpc64" => "ppc64",
        _ => panic!("target arch cannot be mapped to a meson cpu family: {rust_arch}")
    }
}

fn run(cmd: &mut Command, program: &str) {
    eprintln!("running: {:?}", cmd);
    let status = match cmd.status() {
        Ok(status) => status,
        Err(ref e) if e.kind() == std::io::ErrorKind::NotFound => {
            fail(&format!(
                "failed to execute command: {}\nis `{}` not installed?",
                e, program
            ));
        }
        Err(e) => fail(&format!("failed to execute command: {}", e)),
    };
    if !status.success() {
        if status.code() == Some(127) {
            fail(&format!(
                "command did not execute successfully, got: {}, is `{}` not installed?",
                status, program
            ));
        }
        fail(&format!(
            "command did not execute successfully, got: {}",
            status
        ));
    }
}

fn fail(s: &str) -> ! {
    panic!("\n{}\n\nbuild script failed, must exit now", s)
}

/// Compile the native library rooted at `path` with the default Meson options.
/// This will return the directory in which the library was installed.
pub fn compile(path: impl AsRef<Path>) -> PathBuf {
    Config::new(path).compile()
}