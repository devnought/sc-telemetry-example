fn main() -> Result<(), Box<dyn std::error::Error>> {
    tonic_prost_build::configure()
        .build_server(false)
        .compile_protos(&["proto/sc/game/telemetry/v1/api.proto"], &["proto"])?;
    Ok(())
}
