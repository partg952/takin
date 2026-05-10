use std::{collections::HashMap, fs, process::Command};

use serde::Deserialize;
#[derive(Debug, Deserialize)]
pub struct ComposeFile {
    pub services: HashMap<String, Service>,
}
#[derive(Debug, Deserialize)]
pub struct Service {
    pub container_name: Option<String>,
    pub image: Option<String>,
}
pub fn parse_contents(contents: &String) -> ComposeFile {
    let compose: ComposeFile = serde_yaml::from_str(contents).unwrap();
    compose
}

pub fn read_file() -> String {
    let file_contents = fs::read_to_string("docker-compose.yml").unwrap();
    file_contents
}

pub fn start_compose() {
    let output = Command::new("docker")
        .args(["compose", "up", "-d"])
        .output()
        .expect("failed to run docker compose up");

    for line in String::from_utf8_lossy(&output.stdout).lines() {
        println!("{line}");
    }

    for line in String::from_utf8_lossy(&output.stderr).lines() {
        eprintln!("{line}");
    }

    if !output.status.success() {
        panic!("docker compose up failed");
    }
}
