# Drift

## Reläet

### Release-artefakter (GitHub Actions, på taggad release)
| Artefakt | Till vad |
|---|---|
| `VoidDesk-Host-Setup.exe` (NSIS, Tauri) | Familjens datorer |
| `client.exe` | Robins dator |
| `manifest.json` (rotsignerat, se nedan) | Hostarnas uppdateringskontroll |
| `ghcr.io/synt3x/voiddesk-relay:<version>` och `:latest` (**publik** image) | Servern: `docker compose pull && docker compose up -d` med `deploy/docker-compose.yml`. Ingen `docker login` behövs. |
| `relay.exe` | **Bara för test eller LAN.** Härdningen i security.md (icke-root, skrivskyddat filsystem, `cap_drop`, Docker secrets) gäller bara i containern. Kör inte `relay.exe` mot internet. |

`voiddesk-admin` byggs **bara lokalt** och läggs aldrig i publika releaser, eftersom den hanterar rotnyckeln.

Allt ligger i **ett publikt repo**: koden och GitHub Releases. Hostar uppdaterar sig därifrån utan token.

**Insatt vid bygget, aldrig i koden** (Actions-variabler/secrets): rotnyckelns publika del, hjälparens namn i installern, och tills vidare relä-fingeravtrycket (öppen fråga, se roadmap.md). **Reläets adress bakas inte in**, den skrivs in i installern och i klienten. Port 51981 används om ingen port anges.

**Repo-inställningar (Robins val):** stäng av eller begränsa issues och PR från utomstående, slå på secret scanning, push protection och private vulnerability reporting.

- Körs med `docker compose -f deploy/docker-compose.yml up -d` på en server med publik IP. Ett domännamn behövs inte.
- Port **51981** (TCP och UDP) måste vara öppen i serverns brandvägg.
- Första starten skapar reläets nyckel i volymen `relay-data` och skriver ut dess fingeravtryck. Fingeravtrycket sätts tills vidare in i host-installern vid bygget och anges i klienten (öppen fråga, se roadmap.md).
- Byter du server: flytta volymen `relay-data` så att nyckeln följer med. Byter du bara adress räcker en ny rotsignerad `RelayConfig` via det gamla reläet, eller att den nya adressen skrivs in på hosten.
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

1. Tagga `vX.Y.Z`. CI bygger alla artefakter och lägger dem i ett **utkast** till GitHub Release.
2. Ladda ner `VoidDesk-Host-Setup.exe` från utkastet och kör `voiddesk-admin sign-release <fil> --version X.Y.Z` med rotnyckeln (USB). Det skapar ett signerat `manifest.json`. Rotnyckeln finns aldrig i CI.
3. Ladda upp `manifest.json` till utkastet och publicera releasen.
4. Kör `voiddesk-admin announce X.Y.Z`. Reläet berättar för hostarna att versionen finns.
5. Hostarna hämtar från GitHub, kontrollerar signatur och sha256, och uppdaterar sig när ingen session pågår.

Nya användare laddar ner installern från GitHub Releases-sidan (länken skickar du själv).

## Rotnyckeln och operatörs-CA:n

- Rotnyckeln skapas med `voiddesk-admin init-root` på en dator du litar på. Förvaras **offline** (USB), används bara för releaser, `RelayConfig` och för att skapa eller byta operatörs-CA:n.
- Operatörs-CA:n (`voiddesk-admin init-operator-ca`) ligger på din vardagsdator och signerar klienter, hostar och spärrlistor.

### Backup av nycklarna

| Nyckel | Var | Backup | Om den går förlorad |
|---|---|---|---|
| Rotnyckel | USB, offline | En andra USB-sticka på ett annat ställe | Inga host-uppdateringar, ingen ny `RelayConfig`, ingen ny operatörs-CA. Alla hostar måste installeras om med en ny publik nyckel. |
| Operatörs-CA | Robins dator | **Öppen fråga:** lösenordsskyddad kopia offline, eller en rotsignerad ersättare | Inga nya klienter, hostar eller spärrlistor. När spärrlistan går ut blir Direct till Approve login. |
| `data_key` | `deploy/secrets/data_key` på servern | Separat, inte i samma kopia som databasen | Databasen går inte att läsa: relä-identiteten och TOTP-hemligheterna är borta. |
| Klientnyckel | Robins dator | Ingen. Skapa en ny klient och signera den med operatörs-CA:n. | Den nya klienten måste läggas till på varje host. |
| Adressbok (anteckningar, favoriter) | Robins dator | **Ingen. Robin accepterar att den försvinner.** | Datorlistan kommer från reläet, men anteckningar, favoriter och namn är borta. |
| Telefon med TOTP | Robins telefon | **Öppen fråga** | Robin kan inte logga in på reläet. |

- Om rotnyckeln läcker: alla hostar måste installeras om med en ny publik nyckel. Det finns ingen automatisk väg runt det.

## Felsökning

Fylls på allt eftersom.
