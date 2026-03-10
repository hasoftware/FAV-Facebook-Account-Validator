# IAV - Instagram Account Validator

**A high-performance tool for bulk Instagram account status verification, built with Rust.**

---

## About

IAV (Instagram Account Validator) is a desktop application that checks the status of Instagram accounts in bulk. It classifies each account as:

- **Live** - Account is active and functioning normally
- **Die** - Account is locked, checkpointed, disabled, or does not exist
- **Unknown** - Status could not be determined

## Features

### Account Checking
- Multi-threaded processing (up to 1,000 concurrent workers)
- Two API modes: Web GraphQL and Android API
- Automatic retry on network/proxy errors
- Two data format options: `user|pass|...` (pipe) and `user:pass|...` (colon)

### Proxy Support
- HTTP, HTTPS, and SOCKS5 proxies
- Import proxy list from `.txt` file
- Random proxy rotation per request

### User Interface
- Dark Mode and Light Mode with one-click toggle
- Multi-language support: Vietnamese, English, Russian, Chinese
- Custom title bar with rounded window corners
- Real-time statistics (Live / Die / Retry / Unknown)
- Progress bar with checks-per-second speed indicator
- Google Inter font with Noto Sans SC fallback for CJK characters

### Output
- Automatic result folder creation (timestamped)
- Categorized output files:
  - `IGLive.txt` - Live accounts
  - `IGDie.txt` - Dead accounts
  - `Unknown_IGStatus.txt` - Undetermined status
  - `InvalidIGData.txt` - Invalid input data
  - `RemainData.txt` - Unchecked data (if stopped early)

## System Requirements

| Requirement | Details |
|---|---|
| OS | Windows 10/11 (64-bit) |
| RAM | 256MB minimum |
| GPU | OpenGL 2.0+ (for GUI rendering) |
| Network | Internet connection required |

## Installation

### Option 1: Pre-built binary
Download `iav-instagram-account-validate.exe` from the `target/release/` directory and run it directly. No installation required.

### Option 2: Build from source

```bash
git clone <repo-url>
cd IAV-Instagram-Account-Validate
cargo build --release
```

The binary will be at `target/release/iav-instagram-account-validate.exe`.

**Build requirements:**
- Rust 1.75 or later
- Cargo (included with Rust)

## Usage

### Step 1: Prepare data
Create a `.txt` file with one account per line:

```
# Pipe format (user|pass|...)
user1|pass1|ds_user_id=12345;sessionid=xxx;...
user2|pass2|ds_user_id=67890;sessionid=yyy;...

# Colon format (user:pass|...)
user1:pass1|ds_user_id=12345;sessionid=xxx;...
user2:pass2|ds_user_id=67890;sessionid=yyy;...
```

### Step 2: Configure
1. Select your data format (`user|pass|...` or `user:pass|...`)
2. Set the number of threads (default: 10)
3. Choose API version (Web GraphQL or Android)
4. (Optional) Import a proxy list

### Step 3: Run
1. Click **DATA** to import your account file
2. Click **START** to begin checking
3. Monitor progress in real-time
4. Click **RESULT FOLDER** to open the output directory

## Project Structure

```
src/
  main.rs              Entry point, window configuration
  app.rs               GUI layout and application logic (egui)
  worker.rs            Multi-threaded account checker engine
  config.rs            Configuration management (config.toml)
  i18n.rs              Internationalization (4 languages)
  theme.rs             Dark/Light theme color system
  utils.rs             Utility functions
  api/
    mod.rs             API module exports
    traits.rs          IgAccountQueryApi trait definition
    web_api.rs         Instagram Web GraphQL API
    android_api.rs     Instagram Android API
  http/
    mod.rs             HTTP module exports
    client.rs          reqwest client builder (proxy support)
    user_agent.rs      User-Agent strings and request headers
  models/
    mod.rs             Model exports
    result.rs          API result types
    status.rs          Status code enumeration
    proxy.rs           Proxy string parsing and management
  fonts/
    Inter.ttf          Google Inter font (Latin/Cyrillic/Vietnamese)
    NotoSansSC.ttf     Noto Sans SC font (CJK characters)
  img/
    hasoftware.ico     Application icon
```

## Configuration

Settings are stored in `config/config.toml` (same directory as the executable):

```toml
threads = 10
api_version = "web"
timeout_secs = 30
theme = "dark"
language = "vi"
data_format = "pipe"
```

| Parameter | Values | Description |
|---|---|---|
| `threads` | 1 - 1000 | Number of concurrent workers |
| `api_version` | `web` / `android` | Instagram API version |
| `timeout_secs` | 1 - 300 | Request timeout in seconds |
| `theme` | `dark` / `light` | UI theme |
| `language` | `vi` / `en` / `ru` / `zh` | Interface language |
| `data_format` | `pipe` / `colon` | Account data delimiter format |

## Dependencies

| Crate | Purpose |
|---|---|
| eframe / egui | GUI framework |
| tokio | Async runtime |
| reqwest | HTTP client with proxy and SOCKS support |
| serde / toml | Configuration serialization |
| regex | Data parsing |
| image | Icon processing |
| rfd | Native file dialogs |
| open | URL launcher |
| chrono | Timestamp generation |

## Trusted Partners

- [Ukey.vn](https://ukey.vn)
- [UCerts.io](https://ucerts.io)
- [UApps.io](https://uapps.io)
- [Umulti.com](https://umulti.com)
- [Muafollowgiare.com](https://muafollowgiare.com)

## Contact

- **Telegram**: [@Hoanganhdev](https://t.me/Hoanganhdev)
- **Facebook**: [Hoang Anh](https://facebook.com/100007353125377)

## License

This software is released under a custom proprietary license. See [LICENSE](LICENSE) for full terms.

---

Copyright (c) 2025 HASOFTWARE. All rights reserved.
