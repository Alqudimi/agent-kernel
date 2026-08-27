use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum Capability {
    #[serde(rename = "fs.read")]
    FileRead(String),
    #[serde(rename = "fs.write")]
    FileWrite(String),
    #[serde(rename = "net.connect")]
    NetConnect(String),
    #[serde(rename = "tool.execute")]
    ToolExecute(String),
    #[serde(rename = "env.read")]
    EnvRead(String),
}

impl fmt::Display for Capability {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Capability::FileRead(path) => write!(f, "fs.read:{}", path),
            Capability::FileWrite(path) => write!(f, "fs.write:{}", path),
            Capability::NetConnect(host) => write!(f, "net.connect:{}", host),
            Capability::ToolExecute(name) => write!(f, "tool.execute:{}", name),
            Capability::EnvRead(var) => write!(f, "env.read:{}", var),
        }
    }
}

pub struct Policy {
    pub capabilities: Vec<Capability>,
}

impl Policy {
    pub fn new(capabilities: Vec<Capability>) -> Self {
        Self { capabilities }
    }

    pub fn has_capability(&self, cap: &Capability) -> bool {
        self.capabilities.contains(cap)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_policy_has_capability() {
        let cap1 = Capability::FileRead("/tmp".to_string());
        let cap2 = Capability::ToolExecute("search".to_string());
        let policy = Policy::new(vec![cap1.clone()]);

        assert!(policy.has_capability(&cap1));
        assert!(!policy.has_capability(&cap2));
    }
}
