mod compose;
mod log_streaming;
use crate::{
    compose::compose::{parse_contents, read_file, start_compose},
    log_streaming::streaming::stream_containers,
};
use bollard::Docker;
use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    Run,
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Run => {
            let docker_conn = Docker::connect_with_socket_defaults().unwrap();
            let file_contents = read_file();
            let compose_file_contents = parse_contents(&file_contents);

            start_compose();
            stream_containers(&docker_conn, &compose_file_contents)
                .await
                .unwrap();
        }
    }
}
