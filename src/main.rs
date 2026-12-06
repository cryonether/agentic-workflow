
use rig::prelude::*;
use rig::providers::ollama::{self, Ollama, OllamaConfig};
use rig::rig_reqwest::reqwest::Client;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Connect to local Ollama
    let client = OllamaConfig::new()
        .with_base_url("http://10.0.0.232:11434")
        .client();

    // Select model
    let model = client.completion("qwen4:35b-a3b");

    // Create agent
    let agent = rig::agent::AgentBuilder::new(model)
        .preamble("You are a helpful AI assistant.")
        .build();

    // Send prompt
    let response = agent
        .prompt("Explain Rust ownership in simple terms.")
        .await?;

    println!("{}", response);

    Ok(())
}
