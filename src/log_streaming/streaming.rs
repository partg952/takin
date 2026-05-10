use tokio::task::JoinHandle;

use bollard::{Docker, container::LogOutput, query_parameters::LogsOptions};
use futures_util::TryStreamExt;

use crate::compose::compose::ComposeFile;

fn print_log_lines(container_name: &str, message: &[u8], is_error: bool) {
    let message = String::from_utf8_lossy(message);

    for line in message.lines() {
        if line.trim().is_empty() {
            continue;
        }

        if is_error {
            eprintln!("[{container_name}] {line}");
        } else {
            println!("[{container_name}] {line}");
        }
    }
}

pub async fn stream_logs(
    docker_conn: &Docker,
    container_name: &str,
) -> Result<(), bollard::errors::Error> {
    let mut logs_stream = docker_conn.logs(
        container_name,
        Some(LogsOptions {
            follow: true,
            stdout: true,
            stderr: true,
            timestamps: true,
            tail: "10".to_string(),
            ..Default::default()
        }),
    );
    while let Some(log_result) = logs_stream.try_next().await? {
        match log_result {
            LogOutput::StdOut { message } => {
                print_log_lines(container_name, &message, false);
            }
            LogOutput::StdErr { message } => {
                print_log_lines(container_name, &message, true);
            }
            LogOutput::StdIn { message } | LogOutput::Console { message } => {
                print_log_lines(container_name, &message, false);
            }
        }
    }

    Ok(())
}
pub async fn stream_containers(
    docker_conn: &Docker,
    compose_file_contents: &ComposeFile,
) -> Result<(), bollard::errors::Error> {
    let mut handles_vector: Vec<JoinHandle<Result<(), bollard::errors::Error>>> = Vec::new();

    for (service_name, service) in compose_file_contents.services.iter() {
        let container_name = service
            .container_name
            .as_deref()
            .unwrap_or(service_name)
            .to_string();
        let docker = docker_conn.clone();
        let container_async_instance =
            tokio::spawn(async move { stream_logs(&docker, &container_name).await });
        handles_vector.push(container_async_instance);
    }

    for handle in handles_vector {
        match handle.await {
            Ok(Ok(())) => {}
            Ok(Err(error)) => eprintln!("Error streaming logs: {error}"),
            Err(error) => eprintln!("Log streaming task failed: {error}"),
        }
    }

    Ok(())
}
