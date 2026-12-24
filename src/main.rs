use clap::Parser;
use tonic::{
    Request,
    metadata::{Ascii, MetadataValue},
    transport::Endpoint,
};

use crate::telemetry::{
    TelemetryStreamRequest, game_telemetry_service_client::GameTelemetryServiceClient,
};

mod telemetry {
    #![allow(clippy::all, clippy::pedantic, clippy::nursery)]
    include!(concat!(env!("OUT_DIR"), "/sc.game.telemetry.v1.rs"));
}

#[derive(Debug, Parser)]
struct Args {
    /// Telemetry passphrase
    passphrase: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let passphrase =
        format!("Bearer {}", args.passphrase.as_str()).parse::<MetadataValue<Ascii>>()?;

    let channel = Endpoint::from_static("http://localhost:2942")
        .connect()
        .await?;

    let mut client =
        GameTelemetryServiceClient::with_interceptor(channel, move |mut req: Request<()>| {
            req.metadata_mut()
                .insert("authorization", passphrase.clone());

            Ok(req)
        });

    let mut stream = client
        .telemetry_stream(TelemetryStreamRequest::default())
        .await?
        .into_inner();

    while let Some(message) = stream.message().await? {
        println!("{message:?}");
    }

    Ok(())
}
