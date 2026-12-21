fn main() {
    println!("cargo:rerun-if-env-changed=BOOST_VOICES_VERSION");
    println!("cargo:rerun-if-changed=../../VERSION");
}
