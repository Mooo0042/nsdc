# Discord Moderation Bot (Rust Edition)

A powerful, multi-server Discord moderation bot written in Rust with Supabase backend and web dashboard.

## Features

- ✅ Multi-server support with isolated configurations
- 🔒 Password-protected per-server settings
- 🚫 Regex-based message pattern banning
- 🛡️ Protected roles (immune from auto-moderation)
- 🪤 Trap channels (auto-ban anyone who posts)
- 🌐 Modern web dashboard for configuration
- 💾 Supabase PostgreSQL backend
- 🦀 Written in Rust for performance and safety

## Prerequisites

- Rust (latest stable version)
- Discord Bot Token
- Supabase Account (free tier works)

## Setup Instructions

### 1. Create Discord Bot

1. Go to [Discord Developer Portal](https://discord.com/developers/applications)
2. Create a new application
3. Go to the "Bot" section and create a bot
4. Copy the bot token
5. Enable these Privileged Gateway Intents:
   - Server Members Intent
   - Message Content Intent
6. Go to OAuth2 → URL Generator
7. Select scopes: `bot`, `applications.commands`
8. Select permissions: `Ban Members`, `Read Messages/View Channels`, `Send Messages`, `Manage Messages`
9. Copy the generated URL and invite the bot to your server

### 2. Setup Supabase

1. Create a free account at [Supabase](https://supabase.com)
2. Create a new project
3. Go to SQL Editor and run the `supabase_setup.sql` script Warning currently brocken/not up to date
4. Go to Settings → API
5. Copy your project URL and anon/service key

### 3. Configure the Bot

1. Clone this repository
2. Copy `.env.example` to `.env`:
   ```bash
   cp .env.example .env
   ```
3. Edit `.env` and fill in your values:
   ```
   DISCORD_TOKEN=your_bot_token_here
   SUPABASE_URL=https://xxx.supabase.co
   SUPABASE_KEY=your_supabase_key_here
   ```

### 4. Build and Run

```bash
# Build the project
cargo build --release

# Run the bot
cargo run --release
```

The bot will start on port 8080 by default.

### 5. Configure Your Server

1. Open the web dashboard at `http://localhost:8080` (or your server IP)
2. Click "Setup New Guild"
3. Enter your Guild ID (Server ID) and create a secure password
4. Login with your credentials
5. Configure:
   - Banned patterns (regex patterns to auto-ban users)
   - Protected roles (role IDs that are immune to auto-moderation)
   - Trap channel (channel ID where anyone who posts gets banned)

## Getting Your Guild ID

1. Enable Developer Mode in Discord (Settings → Advanced → Developer Mode)
2. Right-click your server icon → Copy ID

## Getting Role IDs

1. Enable Developer Mode in Discord
2. Right-click any role → Copy ID

## Getting Channel IDs

1. Enable Developer Mode in Discord
2. Right-click any channel → Copy ID

## API Endpoints

- `POST /setup` - Setup a new guild configuration
- `POST /login` - Login to get a session token
- `POST /config` - Get guild configuration
- `POST /patterns/add` - Add a banned pattern
- `POST /patterns/remove` - Remove a banned pattern
- `POST /roles/add` - Add a protected role
- `POST /roles/remove` - Remove a protected role
- `POST /trap-channel` - Set the trap channel

## Security Notes

- Each guild has its own password-protected configuration
- Passwords are hashed with bcrypt before storage
- Session tokens are required for all configuration changes
- Protected roles cannot be auto-banned
- The bot needs proper Discord permissions to function

## Production Deployment

For production deployment:

1. Use a proper reverse proxy (nginx/Caddy) with HTTPS
2. Set strong passwords for each guild
3. Use Supabase service role key for better security
4. Consider implementing rate limiting
5. Set up proper logging and monitoring

## Troubleshooting

**Bot not responding:**
- Check if bot is online in Discord
- Verify bot has proper permissions in your server
- Check the console for error messages

**Can't login to dashboard:**
- Make sure you've run setup first
- Verify your Guild ID is correct
- Check if the bot is running

**Patterns not working:**
- Ensure your regex patterns are valid
- Test patterns in a regex tester first
- Check bot has permission to ban members

## License

MIT License - feel free to modify and use as needed.

## Contributing

Pull requests are welcome! For major changes, please open an issue first.
