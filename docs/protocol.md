# Protokoll (utkast)

Delade typer ligger i `crates/proto` (`relay.rs`, `session.rs`, `frame.rs`, `ids.rs`). Ramning: 4 byte längd (big-endian) + postcard, max 4 KB före inloggning och 4 MB efter. Serialisering: `postcard` (kompakt, serde). Allt versioneras med ett `proto_version`-fält i handskakningen.

## Host ↔ relä (kontrollkanal)

| Meddelande | Riktning | Innehåll |
|---|---|---|
| `HostHello` | host → relä | host-ID, publik nyckel, signatur över utmaning, host-version |
| `Presence` | host → relä | varje minut: `active_bucket` (now / <5 min / <1 h / >1 h / hidden) |
| `SessionOffer` | relä → host | en klient vill ansluta: klientcertifikat, sessions-ID |
| `UpdateAvailable` | relä → host | bara versionsnummer. Hosten hämtar manifest (signerat: produkt, arkitektur, version, sha256, lägsta version) och fil från sin inbyggda GitHub Releases-adress. |
| `RelayConfig` | relä → host | reläadresser + relä-identitet, signerat av roten, med löpnummer |

## Klient ↔ relä

| Meddelande | Riktning | Innehåll |
|---|---|---|
| `OperatorLogin` | klient → relä | klientcertifikat, signatur över utmaning, TOTP |
| `HostList` | relä → klient | per host: ID, signerad hostnyckel, online, `last_seen`, `active_bucket`, version (systeminfo hämtas end-to-end från hosten) |
| `PresenceChanged` | relä → klient | push när en host går online/offline |
| `Connect` | klient → relä | host-ID, önskat sessionsslag (control / view / terminal) |
| `Enroll` | ny klient → relä | publik nyckel, enhetsnamn. Hamnar i reläets historik som "New client wants access". |
| `RelayLog` | relä → klient | händelser: enroll, misslyckade inloggningar, sessioner, online/offline, uppdateringar |
| `AcceptClient` | klient → relä | certifikat för en ny klient, signerat med rotnyckeln lokalt |
| `Block` / `Unblock` | klient → relä | klientnyckel eller IP |
| `AcceptHost` | klient → relä | godkänn en väntande host så att den syns i adressboken |
| `AddRequest` | klient → relä → host | "Ask to be added": klient-ID, nyckel, enhetsnamn. Hosten avvisar den om en session pågår. |
| `RevocationList` | relä → host | spärrade klientnycklar, löpnummer, giltig till (7 dagar), signerat av operatörs-CA:n |
| `Enroll` / `AcceptHost` | — | kräver att Robin anger/jämför en säkerhetskod (se security.md) |

## Klient ↔ host (inuti Noise, reläet ser bara krypterade ramar)

Kanaler (multiplexade): `control`, `video`, `audio`, `input`, `clipboard`, `files`, `terminal`. Ingen chatt.

| Meddelande | Kanal | Innehåll |
|---|---|---|
| `Auth` | control | PAKE-meddelanden (när klienten inte är betrodd) |
| `Approval` | control | väntar / godkänd med behörigheter (skärm alltid, mus+tangentbord, filer, systemljud) / nekad / timeout (30 s) |
| `StreamConfig` | control | optimize (auto/speed/balanced/quality), fps (15/30/60/auto), max bitrate, vald skärm, ljud på/av |
| `VideoFrame` | video | codec, nyckelbild ja/nej, data |
| `Cursor` | video | position, form (vid ändring) |
| `Stats` | control | RTT, förlust, faktisk fps, bitrate, codec |
| `AudioFrame` | audio | Opus-ram (bara om användaren kryssat i "hear system audio") |
| `Key`/`Mouse` | input | scankod, upp/ner, knappar, scroll |
| `SystemInfo` | control | Windows-version, uptime, disk, väntande uppdateringar |
| `Disconnect` | control | orsak (operatör / användare / timeout / fel) |

Felkoder och exakta format beskrivs här när de implementeras.
