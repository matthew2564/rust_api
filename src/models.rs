use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Item {
    pub id: Uuid,
    pub name: String,
    pub description: String,
}
