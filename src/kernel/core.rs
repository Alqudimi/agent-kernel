use crate::security::{Capability, Policy};
use crate::resource::{ResourceQuota, ResourceUsage};
use uuid::Uuid;
use std::sync::Arc;
use tokio::sync::Mutex;
use anyhow::Result;

pub struct AgentContext {
    pub id: Uuid,
    pub name: String,
    pub policy: Policy,
    pub quota: ResourceQuota,
    pub usage: ResourceUsage,
}

pub struct Kernel {
    agents: Arc<Mutex<Vec<AgentContext>>>,
}

impl Kernel {
    pub fn new() -> Self {
        Self {
            agents: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub async fn spawn_agent(&self, name: String, capabilities: Vec<Capability>, quota: ResourceQuota) -> Result<Uuid> {
        let id = Uuid::new_v4();
        let agent = AgentContext {
            id,
            name: name.clone(),
            policy: Policy::new(capabilities),
            quota,
            usage: ResourceUsage::new(),
        };

        let mut agents = self.agents.lock().await;
        agents.push(agent);
        
        tracing::info!("Spawned agent {} with ID {}", name, id);
        Ok(id)
    }

    pub async fn execute_tool(&self, agent_id: Uuid, tool_name: &str) -> Result<String> {
        let agents = self.agents.lock().await;
        let agent = agents.iter().find(|a| a.id == agent_id)
            .ok_or_else(|| anyhow::anyhow!("Agent not found"))?;

        let cap = Capability::ToolExecute(tool_name.to_string());
        if !agent.policy.has_capability(&cap) {
            return Err(anyhow::anyhow!("Permission denied: {}", cap));
        }

        if !agent.usage.check_quota(&agent.quota) {
            return Err(anyhow::anyhow!("Quota exceeded for agent {}", agent_id));
        }

        // Simulating tool execution
        agent.usage.track_tokens(100);
        tracing::info!("Agent {} executing tool {}", agent_id, tool_name);
        
        Ok(format!("Tool {} executed successfully", tool_name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_spawn_and_execute() {
        let kernel = Kernel::new();
        let caps = vec![Capability::ToolExecute("test_tool".to_string())];
        let quota = ResourceQuota {
            max_tokens_per_minute: 100,
            max_memory_bytes: 1024,
        };

        let id = kernel.spawn_agent("TestAgent".to_string(), caps, quota).await.unwrap();
        
        // Authorized execution
        let res = kernel.execute_tool(id, "test_tool").await;
        assert!(res.is_ok());

        // Unauthorized execution
        let res = kernel.execute_tool(id, "malicious_tool").await;
        assert!(res.is_err());
    }
}
