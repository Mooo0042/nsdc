use anyhow::Result;
use uuid::Uuid;
use bcrypt::{hash, verify, DEFAULT_COST};
use reqwest::Client;
use crate::models::GuildConfig;

pub struct Database {
    client: Client,
    base_url: String,
    api_key: String,
}

impl Database {
    pub fn new(url: &str, key: &str) -> Self {
        Self {
            client: Client::new(),
            base_url: format!("{}/rest/v1", url),
            api_key: key.to_string(),
        }
    }

    pub async fn create_guild_config(&self, guild_id: i64, password: &str) -> Result<GuildConfig> {
        let password_hash = hash(password, DEFAULT_COST)?;
        let id = Uuid::new_v4().to_string();

        // Supabase REST API expects an array for inserts
        let body = serde_json::json!([{
            "id": id,
            "guild_id": guild_id,
            "password_hash": password_hash,
            "banned_patterns": Vec::<String>::new(),
            "protected_role_ids": Vec::<i64>::new(),
            "trap_channel_id": 0i64,
        }]);

        let response = self.client
            .post(format!("{}/guild_configs", self.base_url))
            .header("apikey", &self.api_key)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .header("Prefer", "return=representation")
            .json(&body)
            .send()
            .await?;

        let status = response.status();
        let response_text = response.text().await?;
        println!("Supabase status: {}", status);
        println!("Supabase response: {}", response_text);
        
        if !status.is_success() {
            return Err(anyhow::anyhow!("Supabase error: {} - {}", status, response_text));
        }
        
        let configs: Vec<GuildConfig> = serde_json::from_str(&response_text)
            .map_err(|e| anyhow::anyhow!("Failed to parse response: {} - Response was: {}", e, response_text))?;
        
        Ok(configs.into_iter().next().ok_or_else(|| anyhow::anyhow!("No config returned"))?)
    }

    pub async fn get_guild_config(&self, guild_id: i64) -> Result<Option<GuildConfig>> {
        println!("Looking for guild_id: {}", guild_id);
        
        let response = self.client
            .get(format!("{}/guild_configs", self.base_url))
            .header("apikey", &self.api_key)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .query(&[("guild_id", format!("eq.{}", guild_id))])
            .send()
            .await?;

        let response_text = response.text().await?;
        println!("Supabase get response: {}", response_text);
        
        if response_text.is_empty() || response_text == "[]" {
            println!("No config found - response was empty or []");
            return Ok(None);
        }
        
        let configs: Vec<GuildConfig> = serde_json::from_str(&response_text)?;
        println!("Found {} configs", configs.len());
        
        Ok(configs.into_iter().next())
    }

    pub async fn verify_password(&self, guild_id: i64, password: &str) -> Result<bool> {
        let config = self.get_guild_config(guild_id).await?;
        
        match config {
            Some(cfg) => Ok(verify(password, &cfg.password_hash)?),
            None => Ok(false),
        }
    }

    pub async fn update_banned_patterns(&self, guild_id: i64, patterns: Vec<String>) -> Result<()> {
        let body = serde_json::json!({
            "banned_patterns": patterns,
        });

        self.client
            .patch(format!("{}/guild_configs", self.base_url))
            .header("apikey", &self.api_key)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .query(&[("guild_id", format!("eq.{}", guild_id))])
            .json(&body)
            .send()
            .await?;

        Ok(())
    }

    pub async fn update_protected_roles(&self, guild_id: i64, roles: Vec<i64>) -> Result<()> {
        let body = serde_json::json!({
            "protected_role_ids": roles,
        });

        self.client
            .patch(format!("{}/guild_configs", self.base_url))
            .header("apikey", &self.api_key)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .query(&[("guild_id", format!("eq.{}", guild_id))])
            .json(&body)
            .send()
            .await?;

        Ok(())
    }

    pub async fn update_trap_channel(&self, guild_id: i64, channel_id: i64) -> Result<()> {
        let body = serde_json::json!({
            "trap_channel_id": channel_id,
        });

        self.client
            .patch(format!("{}/guild_configs", self.base_url))
            .header("apikey", &self.api_key)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .query(&[("guild_id", format!("eq.{}", guild_id))])
            .json(&body)
            .send()
            .await?;

        Ok(())
    }

    pub async fn add_banned_pattern(&self, guild_id: i64, pattern: String) -> Result<()> {
        let mut config = self.get_guild_config(guild_id).await?
            .ok_or_else(|| anyhow::anyhow!("Guild config not found"))?;
        
        if !config.banned_patterns.contains(&pattern) {
            config.banned_patterns.push(pattern);
            self.update_banned_patterns(guild_id, config.banned_patterns).await?;
        }

        Ok(())
    }

    pub async fn remove_banned_pattern(&self, guild_id: i64, pattern: &str) -> Result<()> {
        let mut config = self.get_guild_config(guild_id).await?
            .ok_or_else(|| anyhow::anyhow!("Guild config not found"))?;
        
        config.banned_patterns.retain(|p| p != pattern);
        self.update_banned_patterns(guild_id, config.banned_patterns).await?;

        Ok(())
    }

    pub async fn add_protected_role(&self, guild_id: i64, role_id: i64) -> Result<()> {
        let mut config = self.get_guild_config(guild_id).await?
            .ok_or_else(|| anyhow::anyhow!("Guild config not found"))?;
        
        if !config.protected_role_ids.contains(&role_id) {
            config.protected_role_ids.push(role_id);
            self.update_protected_roles(guild_id, config.protected_role_ids).await?;
        }

        Ok(())
    }

    pub async fn remove_protected_role(&self, guild_id: i64, role_id: i64) -> Result<()> {
        let mut config = self.get_guild_config(guild_id).await?
            .ok_or_else(|| anyhow::anyhow!("Guild config not found"))?;
        
        config.protected_role_ids.retain(|&r| r != role_id);
        self.update_protected_roles(guild_id, config.protected_role_ids).await?;

        Ok(())
    }
}
