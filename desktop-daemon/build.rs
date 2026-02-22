fn main() {
    println!("cargo:rerun-if-changed=../shared/protocol/packets.proto");
    prost_build::compile_protos(
        &["../shared/protocol/packets.proto"],
        &["../shared/protocol"],
    )
    .unwrap();
}
