use serde::{Deserialize, Serialize};

// Helper function to parse string or i64 - must be at the top
fn string_or_i64<'de, D>(deserializer: D) -> Result<i64, D::Error>
where
    D: serde::Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum StringOrI64 {
        String(String),
        I64(i64),
    }
    
    match StringOrI64::deserialize(deserializer)? {
        StringOrI64::String(s) => s.parse().map_err(serde::de::Error::custom),
        StringOrI64::I64(i) => Ok(i),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuildConfig {
    pub id: String,
    pub guild_id: i64,
    pub password_hash: String,
    pub banned_patterns: Vec<String>,
    pub protected_role_ids: Vec<i64>,
    pub trap_channel_id: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateGuildConfig {
    #[serde(deserialize_with = "string_or_i64")]
    pub guild_id: i64,
    pub password: String,
}

#[allow(dead_code)]
#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateGuildConfig {
    #[serde(deserialize_with = "string_or_i64")]
    pub guild_id: i64,
    pub password: String,
    pub banned_patterns: Option<Vec<String>>,
    pub protected_role_ids: Option<Vec<i64>>,
    pub trap_channel_id: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LoginRequest {
    #[serde(deserialize_with = "string_or_i64")]
    pub guild_id: i64,
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LoginResponse {
    pub success: bool,
    pub token: Option<String>,
    pub message: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AddPatternRequest {
    #[serde(deserialize_with = "string_or_i64")]
    pub guild_id: i64,
    pub token: String,
    pub pattern: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RemovePatternRequest {
    #[serde(deserialize_with = "string_or_i64")]
    pub guild_id: i64,
    pub token: String,
    pub pattern: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AddRoleRequest {
    #[serde(deserialize_with = "string_or_i64")]
    pub guild_id: i64,
    pub token: String,
    #[serde(deserialize_with = "string_or_i64")]
    pub role_id: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RemoveRoleRequest {
    #[serde(deserialize_with = "string_or_i64")]
    pub guild_id: i64,
    pub token: String,
    #[serde(deserialize_with = "string_or_i64")]
    pub role_id: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SetTrapChannelRequest {
    #[serde(deserialize_with = "string_or_i64")]
    pub guild_id: i64,
    pub token: String,
    #[serde(deserialize_with = "string_or_i64")]
    pub channel_id: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub message: String,
}
