use thiserror::Error;

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum DomainError {
    #[error("Node not found: {0}")]
    NodeNotFound(u32),
    #[error("Coordinator node missing in star topology")]
    CoordinatorMissing,
    #[error("Invalid radio configuration: {0}")]
    InvalidRadioConfig(String),
    #[error("Duplicate node ID: {0}")]
    DuplicateNodeId(u32),
    #[error("Validation error: {0}")]
    ValidationError(String),
}
