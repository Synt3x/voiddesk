# Drift

## Reläet

- Körs med `docker compose -f deploy/docker-compose.yml up -d` på en server med publik IP och ett domännamn.
- Caddy sköter TLS-certifikat automatiskt (Let's Encrypt). Port 443 (TCP och UDP för QUIC) måste vara öppen.
- Konfiguration via miljövariabler, se `.env.example`. `.env` checkas aldrig in.

### Data och backup

| Vad | Var | Backup |
|---|---|---|
| Databas (hostar, operatörer, TOTP-hemligheter, närvaro) | volym `relay-data` (SQLite) | Daglig kopia med `sqlite3 .backup`, spara utanför servern |
| Host-releaser | volym `relay-releases` | Kan återskapas från Robins signerade byggen |

Återställning: stoppa reläet, lägg tillbaka databasfilen, starta. Hostarna återansluter själva.

### Loggar

- Strukturerade loggar (`tracing`) till stdout, läses med `docker compose logs`.
- Loggas: anslutningar, inloggningsförsök (lyckade/misslyckade), sessioner start/slut, fel.
- Loggas **aldrig**: lösenord, TOTP-koder, nyckelmaterial, sessionsinnehåll.
- Hälsokoll: `GET /healthz`.

## Release av en ny host

1. Bygg hosten (`cargo build -p voiddesk-host --release`).
2. Kör `voiddesk-admin sign-release <fil> --version X.Y.Z` på din dator. Den signerar med rotnyckeln och laddar upp.
3. Hostarna hämtar, kontrollerar signatur och att versionen är nyare, och uppdaterar sig.

## Rotnyckeln

- Skapas med `voiddesk-admin init-root`. Lösenordsskyddad fil.
- **Gör en backup offline** (t.ex. USB-sticka i en låda). Utan den kan du inte signera nya klienter eller host-versioner.
- Om den läcker: alla hostar måste installeras om med en ny publik nyckel. Det finns ingen automatisk väg runt det.

## Felsökning

Fylls på allt eftersom.
