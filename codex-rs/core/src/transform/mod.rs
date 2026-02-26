//! Protocol transformers for different model providers.
//!
//! This module provides transformers to convert requests and responses
//! between different API formats (OpenAI, Anthropic, GLM, etc.).

use std::sync::Arc;

use anyhow::Result;
use serde_json::Value;

pub mod anthropic_to_openai;
pub mod glm;
pub mod minimax;
pub mod openai_to_anthropic;

pub use anthropic_to_openai::AnthropicToOpenAiResponseTransformer;
pub use glm::GlmTransformer;
pub use minimax::MinimaxTransformer;
pub use openai_to_anthropic::OpenAiToAnthropicTransformer;

/// Trait for transforming requests and responses between different API formats.
pub trait Transformer: Send + Sync {
    /// Get the name of this transformer.
    fn name(&self) -> &str;

    /// Transform a request before sending to the provider.
    fn transform_request(&self, request: Value) -> Result<Value>;

    /// Transform a response received from the provider.
    fn transform_response(&self, response: Value) -> Result<Value>;

    /// Check if this transformer is a no-op for the given request.
    fn is_passthrough(&self, _request: &Value) -> bool {
        false
    }
}

/// A chain of transformers applied in sequence.
#[derive(Clone)]
pub struct TransformChain {
    transformers: Vec<Arc<dyn Transformer>>,
}

impl TransformChain {
    /// Create a new empty transformer chain.
    pub fn new() -> Self {
        Self {
            transformers: Vec::new(),
        }
    }

    /// Add a transformer to the chain.
    pub fn with_transformer(mut self, transformer: Arc<dyn Transformer>) -> Self {
        self.transformers.push(transformer);
        self
    }

    /// Apply all transformers in the chain to a request.
    pub fn apply_request(&self, mut request: Value) -> Result<Value> {
        for transformer in &self.transformers {
            request = transformer.transform_request(request)?;
        }
        Ok(request)
    }

    /// Apply all transformers in the chain to a response.
    pub fn apply_response(&self, mut response: Value) -> Result<Value> {
        for transformer in self.transformers.iter().rev() {
            response = transformer.transform_response(response)?;
        }
        Ok(response)
    }

    /// Check if the entire chain is a passthrough (all transformers are identity).
    pub fn is_passthrough(&self, request: &Value) -> bool {
        self.transformers.iter().all(|t| t.is_passthrough(request))
    }

    /// Get the number of transformers in the chain.
    pub fn len(&self) -> usize {
        self.transformers.len()
    }

    /// Check if the chain is empty.
    pub fn is_empty(&self) -> bool {
        self.transformers.is_empty()
    }
}

impl Default for TransformChain {
    fn default() -> Self {
        Self::new()
    }
}

/// Registry for looking up and creating transformer instances by name.
pub struct TransformRegistry {
    transformers: std::collections::HashMap<String, Arc<dyn Transformer>>,
}

impl TransformRegistry {
    /// Create a new transformer registry with default transformers registered.
    pub fn new() -> Self {
        let mut registry = Self {
            transformers: std::collections::HashMap::new(),
        };

        // Register default transformers
        registry.register("glm", Arc::new(glm::GlmTransformer::default()));
        registry.register("minimax", Arc::new(minimax::MinimaxTransformer));
        registry.register(
            "openai-to-anthropic",
            Arc::new(openai_to_anthropic::OpenAiToAnthropicTransformer),
        );
        registry.register(
            "anthropic-to-openai",
            Arc::new(anthropic_to_openai::AnthropicToOpenAiResponseTransformer),
        );

        registry
    }

    /// Register a transformer with a given name.
    pub fn register(&mut self, name: &str, transformer: Arc<dyn Transformer>) {
        self.transformers.insert(name.to_string(), transformer);
    }

    /// Look up a transformer by name.
    pub fn get(&self, name: &str) -> Option<Arc<dyn Transformer>> {
        self.transformers.get(name).cloned()
    }

    /// Build a transformer chain from a list of transformer names.
    pub fn build_chain(&self, names: &[&str]) -> TransformChain {
        let mut chain = TransformChain::new();
        for name in names {
            if let Some(transformer) = self.get(name) {
                chain = chain.with_transformer(transformer);
            }
        }
        chain
    }
}

impl Default for TransformRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Get the appropriate transformer for a given provider.
///
/// Returns a TransformChain with the appropriate transformers based on the provider.
pub fn get_transformer_for_provider(provider_id: &str) -> TransformChain {
    let registry = TransformRegistry::new();

    match provider_id {
        "zhipu" => registry.build_chain(&["glm"]),
        "minimax" => registry.build_chain(&["minimax"]),
        "openai" => registry.build_chain(&["openai-to-anthropic"]),
        "anthropic" => registry.build_chain(&["anthropic-to-openai"]),
        // Add more providers as needed
        _ => TransformChain::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transform_chain_empty_is_passthrough() {
        let chain = TransformChain::new();
        let request = serde_json::json!({"test": "value"});
        assert!(chain.is_passthrough(&request));
        assert!(chain.is_empty());
    }

    #[test]
    fn test_transform_chain_apply() {
        let chain = TransformChain::new().with_transformer(Arc::new(minimax::MinimaxTransformer));

        let request = serde_json::json!({
            "model": "minimax-m2.5",
            "messages": [{"role": "user", "content": "Hello"}]
        });

        let result = chain.apply_request(request).unwrap();
        // Minimax transformer adds reasoning_split: true
        assert_eq!(result["reasoning_split"], true);
    }

    #[test]
    fn test_registry_get_transformer() {
        let registry = TransformRegistry::new();
        assert!(registry.get("glm").is_some());
        assert!(registry.get("minimax").is_some());
        assert!(registry.get("unknown").is_none());
    }

    #[test]
    fn test_get_transformer_for_provider() {
        let chain = get_transformer_for_provider("zhipu");
        assert!(!chain.is_empty());

        let chain = get_transformer_for_provider("minimax");
        assert!(!chain.is_empty());

        // OpenAI provider uses openai-to-anthropic transformer
        let chain = get_transformer_for_provider("openai");
        assert!(!chain.is_empty());

        // Anthropic provider uses anthropic-to-openai transformer
        let chain = get_transformer_for_provider("anthropic");
        assert!(!chain.is_empty());

        // Unknown providers return empty chain
        let chain = get_transformer_for_provider("unknown");
        assert!(chain.is_empty());
    }
}
