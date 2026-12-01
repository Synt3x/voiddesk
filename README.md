# VoidDesk

[![CI](https://github.com/Synt3x/voiddesk/actions/workflows/ci.yml/badge.svg)](https://github.com/Synt3x/voiddesk/actions/workflows/ci.yml)

Self-hosted remote desktop for Windows, written in Rust. A small relay runs in Docker on your own server. Everything between client and host is end-to-end encrypted, so the relay never sees your screen, keystrokes or passwords.

> **Vibe-coded with Claude.** VoidDesk is written largely by AI (Claude, by Anthropic) under Robin's direction and review. It's a personal project for family and friends, not audited software. Use at your own risk. See [docs/security.md](docs/security.md) and report security issues privately ([SECURITY.md](SECURITY.md)).

> **Status: early development, not ready for use.** Done so far: the shared protocol crate (`crates/proto`) with CI and fuzzing. Next: the relay ([#6](https://github.com/Synt3x/voiddesk/issues/6)). Open questions are tracked as [issues](https://github.com/Synt3x/voiddesk/issues). The screenshots show the design mockup, not the finished app.

| Client | Live session |
|---|---|
| ![Client: computers list](docs/screenshots/client.png) | ![Live session with connection panel](docs/screenshots/session.png) |

| Host | Incoming request | Host settings |
|---|---|---|
| ![Host home](docs/screenshots/host-home.png) | ![Incoming connection request](docs/screenshots/host-request.png) | ![Host settings](docs/screenshots/host-settings.png) |

## What's in it

- **Host:** runs on family PCs as a Windows service. One-time password, trusted keys for unattended access (Direct / Approve login), and it asks before anyone connects.
- **Client:** your computer list with favorites, notes and last active. Connect with one click.
- **Session:** 15/30/60/Auto fps, Speed/Balanced/Quality, system audio with volume, file send, Ctrl+Alt+Del, multiple monitors.
- **Relay:** one Docker container (`ghcr.io/synt3x/voiddesk-relay`). It only forwards encrypted traffic.

## Getting started

```sh
cargo test --workspace                               # build and test everything
docker compose -f deploy/docker-compose.yml up -d    # run the relay (once it exists)
```

## License

GPL-3.0 (version 3 only), see [LICENSE](LICENSE). Source: https://github.com/Synt3x/voiddesk

---

## Dokumentation (svenska)

Gränssnittet är på engelska och följer designen i [mockup/](mockup/README.md) (live: https://claude.ai/artifact/E8ngTgoh824rFv6qdgRiVH). Dokumentationen är på svenska.

| Fil | Innehåll |
|---|---|
| [docs/decisions.md](docs/decisions.md) | Beslutslogg (nyast först) |
| [docs/architecture.md](docs/architecture.md) | Komponenter, nycklar, åtkomst, installation och ihopparning |
| [docs/security.md](docs/security.md) | Hotmodell och härdning av relä och host |
| [docs/protocol.md](docs/protocol.md) | Meddelanden mellan klient, relä och host |
| [docs/structure.md](docs/structure.md) | Mappstruktur och crates |
| [docs/operations.md](docs/operations.md) | Drift av reläet, releaser, backup, loggar |
| [docs/roadmap.md](docs/roadmap.md) | MVP, senare funktioner, öppna frågor, risker |
