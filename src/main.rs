mod database;
mod web;
mod models;

use anyhow::Result;
use serenity::{
    async_trait,
    model::{channel::Message, gateway::Ready},
    prelude::*,
};
use std::sync::Arc;
use tracing::{error, info};

use database::Database;

struct Bot {
    db: Arc<Database>,
}

#[async_trait]
impl EventHandler for Bot {
    async fn message(&self, ctx: Context, msg: Message) {
        if msg.author.bot {
            return;
        }

        let Some(guild_id) = msg.guild_id else {
            return;
        };

        // Get the raw u64 value
        let guild_id_u64 = guild_id.get();
        
        // Convert to i64 using TryFrom to detect overflow
        let guild_id_i64 = match i64::try_from(guild_id_u64) {
            Ok(id) => id,
            Err(_) => {
                error!("Guild ID {} is too large for i64!", guild_id_u64);
                return;
            }
        };
        
        info!("Processing message from {} in guild {} (raw: {})", msg.author.tag(), guild_id_i64, guild_id_u64);

        // Get guild config
        let config = match self.db.get_guild_config(guild_id_i64).await {
            Ok(Some(cfg)) => cfg,
            Ok(None) => {
                info!("No config found for guild {}", guild_id_i64);
                return;
            }
            Err(e) => {
                error!("Failed to get guild config: {}", e);
                return;
            }
        };

        // Check if user is protected
        if let Ok(member) = msg.member(&ctx).await {
            let is_protected = member.roles.iter().any(|role_id| {
                let role_id_i64 = i64::try_from(role_id.get()).unwrap_or(0);
                config.protected_role_ids.contains(&role_id_i64)
            });

            if is_protected {
                info!("User {} is protected, skipping", msg.author.tag());
                return;
            }

            // Check trap channel
            let channel_id_i64 = i64::try_from(msg.channel_id.get()).unwrap_or(0);
            if channel_id_i64 == config.trap_channel_id {
                info!("User {} posted in trap channel, banning", msg.author.tag());
                if let Err(e) = guild_id.ban_with_reason(&ctx, msg.author.id, 0, "Posted in trap channel").await {
                    error!("Failed to ban user: {}", e);
                } else {
                    info!("Banned user {} for posting in trap channel", msg.author.tag());
                }
                return;
            }

            // Check banned patterns
            info!("Checking message '{}' against {} patterns", msg.content, config.banned_patterns.len());
            for pattern in &config.banned_patterns {
                info!("Checking pattern: {}", pattern);
                if let Ok(re) = regex::Regex::new(&format!("(?i){}", pattern)) {
                    if re.is_match(&msg.content) {
                        info!("Message '{}' matched pattern '{}', banning user {}", msg.content, pattern, msg.author.tag());
                        if let Err(e) = guild_id.ban_with_reason(&ctx, msg.author.id, 0, &format!("Matched banned pattern: {}", pattern)).await {
                            error!("Failed to ban user: {}", e);
                        } else {
                            info!("Banned user {} for matching pattern: {}", msg.author.tag(), pattern);
                            let _ = msg.delete(&ctx).await;
                        }
                        return;
                    }
                }
            }
            info!("Message '{}' did not match any patterns", msg.content);
        }
    }

    async fn ready(&self, _: Context, ready: Ready) {
        info!("Bot connected as {}", ready.user.name);
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    // Load environment variables
    dotenv::dotenv().ok();

    let token = std::env::var("DISCORD_TOKEN")
        .expect("Expected DISCORD_TOKEN in environment");

    let supabase_url = std::env::var("SUPABASE_URL")
        .expect("Expected SUPABASE_URL in environment");

    let supabase_key = std::env::var("SUPABASE_KEY")
        .expect("Expected SUPABASE_KEY in environment");

    // Initialize database
    let db = Arc::new(Database::new(&supabase_url, &supabase_key));

    // Initialize bot
    let intents = GatewayIntents::GUILD_MESSAGES
        | GatewayIntents::MESSAGE_CONTENT
        | GatewayIntents::GUILDS
        | GatewayIntents::GUILD_MEMBERS;

    let bot = Bot {
        db: Arc::clone(&db),
    };

    let mut client = Client::builder(&token, intents)
        .event_handler(bot)
        .await?;

    // Start web server
    let web_db = Arc::clone(&db);
    tokio::spawn(async move {
        if let Err(e) = web::start_server(web_db).await {
            error!("Web server error: {}", e);
        }
    });

    // Start bot
    client.start().await?;

    Ok(())
}
