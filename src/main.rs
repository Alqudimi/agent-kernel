mod kernel;
mod security;
mod resource;
mod sandbox;

use crate::kernel::Kernel;
use crate::security::Capability;
use crate::resource::ResourceQuota;
use clap::{Parser, Subcommand};
use anyhow::Result;

#[derive(Parser)]
#[command(name = "agent-kernel")]
#[command(about = "A secure runtime for AI agents", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Spawn a new agent
    Spawn {
        #[arg(short, long)]
        name: String,
    },
    /// Run a demo scenario
    Demo,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    let cli = Cli::parse();

    let kernel = Kernel::new();

    match cli.command {
        Commands::Spawn { name } => {
            let caps = vec![
                Capability::FileRead("/tmp".to_string()),
                Capability::ToolExecute("search".to_string()),
            ];
            let quota = ResourceQuota {
                max_tokens_per_minute: 1000,
                max_memory_bytes: 1024 * 1024 * 100, // 100MB
            };
            let id = kernel.spawn_agent(name, caps, quota).await?;
            println!("Successfully spawned agent with ID: {}", id);
        }
        Commands::Demo => {
            run_demo().await?;
        }
    }

    Ok(())
}

async fn run_demo() -> Result<()> {
    let kernel = Kernel::new();
    
    println!("--- AgentKernel Demo ---");
    
    let caps = vec![
        Capability::ToolExecute("calculator".to_string()),
    ];
    let quota = ResourceQuota {
        max_tokens_per_minute: 500,
        max_memory_bytes: 1024 * 1024 * 50,
    };
    
    let agent_id = kernel.spawn_agent("DemoAgent".to_string(), caps, quota).await?;
    
    println!("Executing authorized tool 'calculator'...");
    match kernel.execute_tool(agent_id, "calculator").await {
        Ok(res) => println!("Result: {}", res),
        Err(e) => println!("Error: {}", e),
    }
    
    println!("Executing unauthorized tool 'filesystem_wipe'...");
    match kernel.execute_tool(agent_id, "filesystem_wipe").await {
        Ok(res) => println!("Result: {}", res),
        Err(e) => println!("Error: {}", e),
    }
    
    Ok(())
}
