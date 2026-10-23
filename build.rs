fn main() {
    println!("cargo:rustc-link-arg=resource.res");
    println!("cargo:rustc-link-arg=/DEF:module.def");
    println!("cargo:rerun-if-changed=resource.rc");
    println!("cargo:rerun-if-changed=module.def");
}
