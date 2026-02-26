//! GLM API transformer.
//!
//! Handles GLM-specific transformations.

use std::sync::Arc;

use anyhow::Result;
use serde_json::Value;

#[derive(Debug, Clone, Default)]
pub struct GlmTransformer;

impl super::Transformer for GlmTransformer {
    fn name(&self) -> &str {
        "glm"
    }

    fn transform_request(&self, request: Value) -> Result<Value> {
        // GLM uses OpenAI-compatible API, no special transformations needed
        Ok(request)
    }

    fn transform_response(&self, response: Value) -> Result<Value> {
        // GLM returns OpenAI-compatible responses, no transformation needed
        Ok(response)
    }

    fn is_passthrough(&self, _request: &Value) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transform::Transformer;

    #[test]
    fn test_transformer_name() {
        let transformer = GlmTransformer;
        assert_eq!(transformer.name(), "glm");
    }

    #[test]
    fn test_is_passthrough() {
        let transformer = GlmTransformer;
        let request = serde_json::json!({"test": "value"});
        assert!(transformer.is_passthrough(&request));
    }
}
