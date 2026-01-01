fn main() {
    cc::Build::new()
        .cpp(true)
        .file("src/xjb_wrapper.cpp")
        .flag("-std=c++20")
        .flag("-O3")
        .flag("-march=native")
        .flag("-fno-exceptions")
        .flag("-fno-rtti")
        .include("xjb/bench")
        .compile("xjb_wrapper");

    println!("cargo:rerun-if-changed=src/xjb_wrapper.cpp");
    println!("cargo:rerun-if-changed=xjb/bench/xjb/xjb.cpp");
}
