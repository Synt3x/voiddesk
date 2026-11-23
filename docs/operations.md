# Drift

## Reläet

### Release-artefakter (GitHub Actions, på taggad release)
| Artefakt | Till vad |
|---|---|
| `host.exe` + installer | Familjens datorer |
| `client.exe` | Robins dator |
| `ghcr.io/<owner>/voiddesk-relay:<version>` och `:latest` | Servern: `docker compose pull && docker compose up -d` med `deploy/docker-compose.yml` |
| `relay.exe` | **Bara för test eller LAN.** Härdningen i security.md (icke-root, skrivskyddat filsystem, `cap_drop`, Docker secrets) gäller bara i containern. Kör inte `relay.exe` mot internet. |

`voiddesk-admin` byggs **bara lokalt** och läggs aldrig i publika releaser, eftersom den hanterar rotnyckeln.

- Körs med `docker compose -f deploy/docker-compose.yml up -d` på en server med publik IP. Ett domännamn behövs inte.
- Port **51981** (TCP och UDP) måste vara öppen i serverns brandvägg.
- Första starten skapar reläets nyckel i volymen `relay-data` och skriver ut dess fingeravtryck. Fingeravtrycket bakas in i host-installern och anges i klienten.
- Byter du server: flytta volymen `relay-data` så att nyckeln följer med. Annars måste alla hostar få en ny installation.
- Konfiguration via miljövariabler, se `.env.example`. `.env` checkas aldrig in.

### Data och backup

| Vad | Var | Backup |
|---|---|---|
| Databas (hostar, operatörer, TOTP-hemligheter, närvaro, historik, spärrlista) + relänyckel | volym `relay-data` (SQLite) | Daglig kopia med `sqlite3 .backup`, spara utanför servern |

| `data_key` | `deploy/secrets/data_key` | **Separat** backup (t.ex. tillsammans med rotnyckelns backup). Utan den går databasen inte att läsa. |

Återställning: stoppa reläet, lägg tillbaka databasfilen och `data_key`, starta. Öppna klienten. Den laddar upp den senaste signerade spärrlistan igen. Hostar som registrerats efter backupen registrerar om sig själva och syns som väntande.

Testa en återställning minst en gång innan familjen börjar använda systemet.

### Loggar

- Strukturerade loggar (`tracing`) till stdout, läses med `docker compose logs`.
- Loggas: anslutningar, inloggningsförsök (lyckade/misslyckade), sessioner start/slut, fel.
- Loggas **aldrig**: lösenord, TOTP-koder, nyckelmaterial, sessionsinnehåll.
- Hälsokoll: `voiddesk-relay healthcheck` (används av Docker). Ingen HTTP-endpoint, eftersom reläet bara har en binär port.
- Robin ser problem i klienten: reläet är nere, ovanligt många misslyckade inloggningar, klientcertifikat som går ut inom 30 dagar, hostar som ligger efter med uppdateringar.

## Release av en ny host

1. Bygg hosten (`cargo build -p voiddesk-host --release`).
2. Kör `voiddesk-admin sign-release <fil> --version X.Y.Z` med rotnyckeln (USB). Det skapar ett signerat `manifest.json`.
3. Skapa en GitHub Release `vX.Y.Z` och ladda upp installern och `manifest.json`.
4. Kör `voiddesk-admin announce X.Y.Z`. Reläet berättar för hostarna att versionen finns.
5. Hostarna hämtar från GitHub, kontrollerar signatur och sha256, och uppdaterar sig när ingen session pågår.

Nya användare laddar ner installern från GitHub Releases-sidan (länken skickar du själv).

## Rotnyckeln och operatörs-CA:n

- Rotnyckeln skapas med `voiddesk-admin init-root` på en dator du litar på. Förvaras **offline** (USB), används bara för releaser, `RelayConfig` och för att skapa eller byta operatörs-CA:n.
- Operatörs-CA:n (`voiddesk-admin init-operator-ca`) ligger på din vardagsdator och signerar klienter, hostar och spärrlistor.
- **Gör en backup offline** (t.ex. USB-sticka i en låda). Utan den kan du inte signera nya klienter eller host-versioner.
- Om den läcker: alla hostar måste installeras om med en ny publik nyckel. Det finns ingen automatisk väg runt det.

## Felsökning

Fylls på allt eftersom.
