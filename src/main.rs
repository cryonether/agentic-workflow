mod weather;

use rig::providers::ollama::OllamaConfig;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Connect to local Ollama
    let client = OllamaConfig::new()
        .with_base_url("http://10.0.0.232:11434")
        .client();

    // Select model
    let model = client.completion("qwen4:35b-a3b");

    // Create agent with weather tool
    let agent = rig::agent::AgentBuilder::new(model)
        .preamble(
            "You are a helpful AI assistant.

            You can retrieve live weather information using
            the get_weather tool.

            When the user asks about current weather,
            always call get_weather.

            Never invent weather information.
            Present the retrieved information clearly."
        )
        .tool(weather::GetWeather)
        .default_max_turns(5)
        .build();

    // Send prompt
    let response = agent
        .prompt("What is the current weather in Vienna?")
        .await?;

    println!("{}", response);

    Ok(())
}