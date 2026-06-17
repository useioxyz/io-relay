# io-relay

I/O Protocol Relay — I/O on every messaging surface.

Runs Telegram, WhatsApp, Signal, and Discord bots. Each wraps the I/O Protocol with session management, self-destruct timers, receipts, and warrant canary.

## Quick Start

```bash
cp relay.example.toml relay.toml
# Edit relay.toml with your bot tokens
cargo run -- --config relay.toml
```

## Commands

| Command | Description |
|---------|-------------|
| `/io <prompt>` | Ask I/O (5 min timer) |
| `/io5 <prompt>` | 5 minute timer |
| `/io1h <prompt>` | 1 hour timer |
| `/canary` | Warrant canary check |
| `/health` | I/O backend health |
| `/wipe` | Destroy session |

## Config

```toml
io_api_url = "https://api.useio.xyz"

[telegram]
token = "..."
bot_username = "..."

[whatsapp]
phone_number_id = "..."
access_token = "..."

[signal]
phone_number = "+..."

[discord]
token = "..."
```

## License

Apache 2.0
