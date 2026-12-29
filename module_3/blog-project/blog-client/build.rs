fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=../blog-server/proto/blog.proto");
    tonic_prost_build::configure()
        .build_server(false)
        .build_client(true)
        .compile_protos(&["../blog-server/proto/blog.proto"], &["../blog-server/proto"])?;
    Ok(())
}
