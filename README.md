<div align="center">

<img width="100%" alt="header" src="https://capsule-render.vercel.app/api?type=waving&height=210&text=Regolo%20Forge%20Bot&fontAlign=50&fontAlignY=36&fontSize=56&desc=Account%20Signup%20%7C%20API%20Key%20Collection%20%7C%20Multi-Account&descAlign=50&descAlignY=58"/>

<img alt="typing" src="https://readme-typing-svg.demolab.com?font=Inter&size=18&duration=3000&pause=650&center=true&vCenter=true&width=900&lines=Email+Account+Signup+%7C+Verification+Challenge;Password+Setup+%7C+OpenID+Session;API+Key+Collection+%7C+apikey.txt;Multi-Account+%7C+Enroll+%7C+Probe+%7C+Proxy+Support"/>

<p>
  <img alt="rust" src="https://img.shields.io/badge/Rust-2021-f74c00?logo=rust&logoColor=white"/>
  <img alt="platform" src="https://img.shields.io/badge/Platform-Regolo%20AI-111111"/>
  <img alt="build" src="https://github.com/Yuurisan-N1/Keys-Regolo/actions/workflows/build.yml/badge.svg"/>
  <img alt="proxy" src="https://img.shields.io/badge/Proxy-Supported-111111"/>
  <img alt="author" src="https://img.shields.io/badge/by-Yuurisandesu-111111"/>
</p>

<p>
  <b>Regolo Forge Bot</b> is a multi-account automation client for Regolo AI.<br/>
  It reads email and password pairs from <code>data.txt</code>, signs every account up through the Regolo SSO, passes the verification challenge automatically, sets the account password, and collects the API key into <code>apikey.txt</code>. Each account gets its own browser device profile tied to the proxy country, and already registered accounts are skipped cleanly on subsequent runs.<br/>
  Built and distributed by <b>Yuurisandesu</b>.
</p>

</div>

---

## Table of Contents

- [Requirements](#requirements)
- [Installation](#installation)
- [Configuration](#configuration)
- [Running the Bot](#running-the-bot)
- [Run Modes](#run-modes)
- [Features](#features)
- [File Structure](#file-structure)
- [Disclaimer](#disclaimer)

---

## Requirements

- Git
- A supported platform: Linux x86_64, Windows x86_64, or macOS Apple Silicon

No compiler or runtime is needed. The bot ships as a prebuilt binary.

---

## Installation

**Clone the repository:**

```bash
git clone https://github.com/Yuurisan-N1/Keys-Regolo.git
cd Keys-Regolo
```

**Download the binary for your platform from the latest release:**

https://github.com/Yuurisan-N1/Keys-Regolo/releases/latest

| File | Platform | Link |
|---|---|---|
| `regolo-bot-linux-x86_64` | Linux x86_64 | [Download](https://github.com/Yuurisan-N1/Keys-Regolo/releases/latest/download/regolo-bot-linux-x86_64) |
| `regolo-bot-macos-aarch64` | macOS Apple Silicon | [Download](https://github.com/Yuurisan-N1/Keys-Regolo/releases/latest/download/regolo-bot-macos-aarch64) |
| `regolo-bot-windows-x86_64` | Windows x86_64 | [Download](https://github.com/Yuurisan-N1/Keys-Regolo/releases/latest/download/regolo-bot-windows-x86_64) |

Place the downloaded binary in the same folder as `data.txt`, `proxy.txt`, and `config.json`.

**Linux / macOS — mark executable:**

```bash
chmod +x regolo-bot-linux-x86_64
```

---

## Configuration

### 1. Accounts (data.txt)

Fill `data.txt` with one account per line in `email|password` format. Blank lines and lines starting with `#` are ignored:

```
first@gmail.com|yourpassword
second@gmail.com|anotherpassword
```

A line without a password is also valid:

```
first@gmail.com|
```

The bot generates a random password on the first run and writes it back into the same line so it is reused on every later run.

### 2. Proxy (proxy.txt)

Fill `proxy.txt` with proxies, one per line (optional, leave empty to connect directly):

```
http://user:pass@host:port
socks5://user:pass@host:port
```

Proxies are assigned to accounts by index in round-robin order. The country is read from the proxy and used to anchor the device profile for that account. Credentials are masked before logging.

### 3. Bot Settings (config.json)

`sleep_seconds` controls how many seconds the bot waits between cycles in loop mode. The default is 3600 (one hour).

---

## Running the Bot

Make `run.sh` executable first (Linux / macOS):

```bash
chmod +x run.sh
```

Then choose a mode:

```bash
./run.sh run            # one pass over data.txt, foreground
./run.sh loop           # repeating passes with sleep between them, foreground
./run.sh enroll         # check data.txt and report account readiness
./run.sh bg             # loop in background, logs to regolo-bot.log
./run.sh bgprobe        # probe in background
./run.sh screen         # loop in a detached screen session
./run.sh stop           # stop the background or screen session
./run.sh probe          # check the host and every proxy without writing anything
./run.sh selftest       # offline checks, no network
```

For background mode, tail the log anytime:

```bash
tail -f regolo-bot.log
```

For screen mode, attach anytime:

```bash
screen -r regolo-bot
```

Press `Ctrl+C` once to stop the bot cleanly when running in foreground.

### Manual run

```bash
# Linux / macOS
./regolo-bot-linux-x86_64

# Windows
.\regolo-bot-windows-x86_64.exe
```

---

## Run Modes

| Mode | Command | Description |
|---|---|---|
| run | `./run.sh run` | One pass over data.txt |
| loop | `./run.sh loop` | Repeating passes with sleep between them |
| enroll | `./run.sh enroll` | Check data.txt and report account readiness |
| bg | `./run.sh bg` | Loop in background with log file |
| bgprobe | `./run.sh bgprobe` | Probe in background |
| screen | `./run.sh screen` | Loop in a detached screen session |
| probe | `./run.sh probe` | Check the host and every proxy without writing anything |
| selftest | `./run.sh selftest` | Offline checks, no network |
| stop | `./run.sh stop` | Stop background or screen session |

---

## Features

### Account Signup
Every row in `data.txt` is submitted to the Regolo SSO registration form. The bot generates a random username alongside the email and submits the form. Accounts that are already registered skip the signup step and go straight to the key collection step.

### Verification Challenge
After the registration form is submitted, the SSO presents a verification challenge. The bot solves it automatically without any manual step.

### Password Setup
Newly registered accounts are redirected to a password setup page. The bot reads the password from `data.txt` for that row, or generates a random one if none is set, and submits it. The generated password is written back into the same line in `data.txt` so it is never lost.

### API Key Collection
After the session is established the bot reads the API key from the account and appends it to `apikey.txt`. Duplicate keys are never written twice. The key is logged in masked form. The account email, password, and device profile are saved to `session.json`.

### Per-Account Device Profile
Every row in `data.txt` gets its own browser device profile: user agent, platform, screen resolution, timezone, and locale. The country is taken from the proxy line and used to anchor the profile so each account looks like a consistent, distinct browser identity across runs.

### Enroll Check
Running enroll reads `data.txt` and reports how many accounts already carry a password, how many still need one, and how many keys are stored in `apikey.txt`. Nothing is written during this mode.

### Probe Mode
Probe checks the Regolo SSO host and reports the exit country of every proxy in `proxy.txt` without signing up or modifying any files.

### Proxy Support
Proxies are loaded from `proxy.txt` and assigned to accounts by position in round-robin order. Running without proxies is fully supported.

### Auto Countdown
After all accounts complete a cycle in loop mode the bot shows a live countdown until the next cycle starts.

---

## File Structure

```text
Keys-Regolo/
├── .github/
│   └── workflows/
│       └── build.yml                    # CI: 3-platform matrix build and test
├── assets/
│   ├── icon.ico                         # Windows binary icon
│   └── icon.png                         # App icon
├── src/
│   ├── challenge/
│   │   ├── altcha.rs                    # Altcha proof-of-work challenge solver (distributed separately)
│   │   ├── anubis.rs                    # Anubis SHA-256 challenge solver (distributed separately)
│   │   └── mod.rs
│   ├── claim/
│   │   ├── password.rs                  # Password setup form parser and submitter
│   │   ├── redirect.rs                  # OAuth redirect follower and token extractor
│   │   └── mod.rs
│   ├── cli/
│   │   ├── accounts.rs                  # Per-account signup, challenge, password, key flow (distributed separately)
│   │   ├── dispatch.rs                  # CLI mode selector
│   │   ├── enroll.rs                    # Enroll check: data.txt and apikey.txt report
│   │   ├── mod.rs
│   │   ├── paste.rs                     # Clipboard and log helper
│   │   ├── probe.rs                     # Probe mode: host and proxy check
│   │   └── selftest.rs                  # Offline self-test checks
│   ├── enroll/
│   │   ├── form.rs                      # Registration form builder and HTML attribute extractor
│   │   ├── mod.rs
│   │   └── submit.rs                    # Registration form submit and birthdate generator
│   ├── identity/
│   │   ├── imprint.rs                   # Device fingerprint builder
│   │   ├── mod.rs
│   │   └── profile.rs                   # Browser device profile: user agent, screen, timezone, locale
│   ├── ledger/
│   │   ├── keys.rs                      # apikey.txt append and read, duplicate guard
│   │   ├── mod.rs
│   │   ├── rows.rs                      # data.txt line parser and password write-back
│   │   └── state.rs                     # session.json load and save
│   ├── net/
│   │   ├── client.rs                    # HTTP client and cookie jar
│   │   ├── egress.rs                    # Proxy picker and exit country check
│   │   ├── gate.rs                      # SSO gate request helper
│   │   ├── mod.rs
│   │   └── proxy.rs                     # Proxy loader and masked display
│   ├── support/
│   │   ├── banner.rs                    # ASCII banner and terminal title
│   │   ├── cfg/
│   │   │   ├── mod.rs
│   │   │   └── schema.rs                # Config schema and sleep setting
│   │   ├── consts/
│   │   │   ├── app.rs                   # File name constants
│   │   │   ├── mod.rs
│   │   │   └── net.rs                   # Base URLs and SSO path constants (distributed separately)
│   │   ├── error.rs                     # Error types and result alias
│   │   ├── log/
│   │   │   ├── format.rs                # Colored log helpers and countdown
│   │   │   ├── init.rs                  # Signal handler setup
│   │   │   └── mod.rs
│   │   ├── mod.rs
│   │   └── scrub.rs                     # HTML text cleaner
│   ├── vault/
│   │   ├── mod.rs
│   │   ├── ticket.rs                    # API key fetch from account session
│   │   └── verify.rs                    # Account verification state check
│   └── main.rs                          # Entry point and mode dispatch
├── .gitignore
├── build.rs                             # Build script: embeds icon into Windows binary
├── Cargo.lock
├── Cargo.toml                           # Project manifest and dependencies
├── config.json                          # Sleep duration setting
├── data.txt                             # Accounts, email|password one per line
├── HOWTO.txt                            # Quick start guide
├── LICENSE                              # GNU AGPL v3.0
├── Makefile                             # make targets: build, release, run, start, clean, size
├── proxy.txt                            # Proxy list (optional)
├── README.md                            # This file
├── run.sh                               # Run helper: run, loop, enroll, bg, bgprobe, screen, probe, selftest, stop
├── apikey.txt                           # Collected API keys, one per line (auto-generated)
└── session.json                         # Account credentials and device profile cache (auto-generated)
```

---

## Disclaimer

This tool is built for educational and technical exploration purposes. Use it wisely and at your own responsibility.

---

<div align="center">
<img width="100%" alt="footer" src="https://capsule-render.vercel.app/api?type=waving&height=120&section=footer"/>
</div>