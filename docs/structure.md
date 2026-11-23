# Struktur (planerad)

Ett Cargo-workspace. Allt delat i `proto` så att klient, relä och host alltid talar samma version.

```
voiddesk/
  Cargo.toml              # workspace
  crates/
    proto/                # meddelandetyper, ramning, Noise/PAKE-hjälp
    relay/                # reläservern (Docker på Linux; byggs även som relay.exe för test/LAN)
    host/                 # Windows-tjänst + agent (+ installer), Tauri-UI
    client/               # operatörsprogrammet, Tauri-UI
    admin/                # voiddesk-admin: rotnyckel, signering, uppladdning
  deploy/
    Dockerfile            # bygger relay i flera steg, liten slutbild
    docker-compose.yml    # relay på port 51981, härdad (se security.md), volymer för data och releaser
    secrets/              # data_key, checkas aldrig in
  .github/workflows/       # CI: test på varje push, release-artefakter på taggar
  docs/                   # se README
  .env.example            # alla miljövariabler för reläet, utan värden
```

Varför så här:
- **`proto` separat**: en ändring i protokollet syns direkt som kompileringsfel i alla delar.
- **`admin` separat**: rotnyckeln ska aldrig hamna i reläets kod eller Docker-bild.
- **`deploy/`**: allt som behövs för att köra reläet på en server på ett ställe.
