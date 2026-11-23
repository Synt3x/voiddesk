# VoidDesk

Egen fjärrstyrning för Windows-datorer, skriven i Rust.

> **Vibe-coded.** VoidDesk is written largely by AI (Claude) under Robin's direction and review. It is a personal project for family and friends, not audited software. Use it at your own risk. See [docs/security.md](docs/security.md) for the threat model, and please report security issues privately (see [SECURITY.md](SECURITY.md)).

- **Relä** – den enda publika delen. Körs i Docker. Håller koll på vilka hostar som är online, kopplar ihop klient och host, och meddelar när en ny host-version finns på GitHub Releases.
- **Host** – körs på användarens Windows-dator som en tjänst. Startar med datorn, visar notis när någon är ansluten och frågar om lov enligt valt läge.
- **Klient** – operatörsprogrammet på din egen dator. Adressbok med online-status, fjärrstyrning, filer, terminal.

All trafik mellan klient och host är **end-to-end-krypterad**. Reläet ser aldrig skärmbild, tangenttryck eller lösenord.

> Status: **under bygge**. Klart: `crates/proto` (meddelandetyper, ramning, signaturer, parning). Nästa: reläet. Se [docs/roadmap.md](docs/roadmap.md).

## Dokumentation

| Fil | Innehåll |
|---|---|
| [docs/decisions.md](docs/decisions.md) | Beslutslogg (nyast först) |
| [docs/architecture.md](docs/architecture.md) | Komponenter, säkerhetsmodell, nycklar, åtkomstlägen |
| [docs/security.md](docs/security.md) | Hotmodell och härdning av relä och host |
| [docs/protocol.md](docs/protocol.md) | Meddelanden mellan klient, relä och host |
| [docs/structure.md](docs/structure.md) | Planerad mappstruktur och crates |
| [docs/operations.md](docs/operations.md) | Drift av reläet, releaser, backup, loggar |
| [docs/roadmap.md](docs/roadmap.md) | MVP, senare funktioner, öppna frågor, risker |

Design: se [mockup2/](mockup2/README.md) (live: https://claude.ai/artifact/E8ngTgoh824rFv6qdgRiVH). Historik: [mockup/](mockup/README.md) (första platta designen) och äldre förslag på https://claude.ai/artifact/VrDW8RdwZjmfXGuQVy1yGW

## Kom igång

```sh
cargo test --workspace             # bygg och testa allt
docker compose -f deploy/docker-compose.yml up -d   # kör reläet
```

## Licens

GPL-3.0 (bara version 3), se [LICENSE](LICENSE). Källkod: https://github.com/Synt3x/voiddesk

## Språk

Gränssnittet är på **engelska** och följer designen i mockup2/. Dokumentationen är på svenska.
