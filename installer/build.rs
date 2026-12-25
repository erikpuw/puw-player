use flate2::Compression;
use flate2::write::GzEncoder;
use std::env;
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;

fn main() {
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    println!("cargo:rerun-if-env-changed=PUW_PLAYER_PAYLOAD");
    let app = env::var_os("PUW_PLAYER_PAYLOAD").map(PathBuf::from);
    let app = app.map_or_else(Vec::new, |exe| {
        println!("cargo:rerun-if-changed={}", exe.display());
        fs::read(&exe).expect("read PUW_PLAYER_PAYLOAD")
    });
    let mut encoder = GzEncoder::new(
        File::create(out_dir.join("payload.gz")).expect("create payload"),
        Compression::best(),
    );
    encoder.write_all(&app).expect("compress payload");
    encoder.finish().expect("finalize payload");

    println!("cargo:rerun-if-changed=../assets/puw.ico");
    println!("cargo:rerun-if-changed=setup.manifest");
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
        return;
    }
    let mut resource = winresource::WindowsResource::new();
    resource
        .set_icon_with_id("../assets/puw.ico", "101")
        .set_manifest_file("setup.manifest")
        .set("CompanyName", "erikpuw")
        .set("ProductName", "Puw Player")
        .set("FileDescription", "Puw Player Setup")
        .set("InternalName", "puw-player-setup")
        .set("OriginalFilename", "puw-player-setup.exe");
    resource.compile().expect("embed icon and manifest");
}
