// cub: plan.json deserialize. Must match schema/plan.schema.json field-for-field.
// cub: plan.json deserialize. Must match schema/plan.schema.json field-for-field.
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Plan {
    pub actions: Vec<String>,
    pub skip: Vec<String>,
    pub reasoning: String,
    pub estimated_ms: u32,
}