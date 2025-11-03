// fn main() {
//     slint_build::compile("ui/main.slint").unwrap();
// }
fn main() {
    // println!(
    //     "cargo:rustc-link-search=/home/c/my_work/rasp/mp3_player/mnt/usr/lib/arm-linux-gnueabihf/"
    // );
    // println!(
    //     "cargo:rustc-link-search=/home/c/my_work/rasp/mp3_player/mnt/usr/lib/gcc/arm-linux-gnueabihf/12/"
    // );
    // // println!("cargo:rustc-link-search=/usr/lib/arm-linux-gnueabihf/");
    // // println!("cargo::rustc-link-arg=--verbose");
    // // println!("cargo::rustc-link-arg=-rpath-link /home/c/my_work/rasp/mp3_player/mnt/usr/lib/arm-linux-gnueabihf/");
    // println!("cargo::rustc-link-arg=-Xlinker");
    // println!("cargo::rustc-link-arg=-rpath-link");
    // println!(
    //     "cargo::rustc-link-arg=/home/c/my_work/rasp/mp3_player/mnt/usr/lib/arm-linux-gnueabihf/"
    // );
    // println!("cargo::rustc-link-arg=-static");
    // println!("cargo::rustc-link-lib=static=thisisc");
    // // println!("cargo::rustc-link-arg=")

    // // println!(
    // //     "cargo::rustc-link-arg=-Xlinker "
    // // );
    // // println!("cargo::rustc-link-arg=--sysroot /usr/arm-linux-gnueabihf/");

    let config = slint_build::CompilerConfiguration::new().with_style("fluent".into());
    slint_build::compile_with_config("./ui/main.slint", config).unwrap();
    // #[cfg(feature = "testing")]
    // slint_build::compile_with_config("ui/main.slint").unwrap();
    // #[cfg(feature = "releasing")]
    // slint_build::compile_with_config(
    //     "ui/main.slint",
    //     slint_build::CompilerConfiguration::new()
    //         .embed_resources(slint_build::EmbedResourcesKind::EmbedForSoftwareRenderer),
    // )
    // .unwrap();
}
