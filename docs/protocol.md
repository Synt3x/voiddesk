# Protokoll (utkast)

Delade typer ligger i `crates/proto` (`relay.rs`, `session.rs`, `frame.rs`, `ids.rs`). Ramning: 4 byte längd (big-endian) + postcard, max 4 KB före inloggning och 4 MB efter. Serialisering: `postcard` (kompakt, serde). Allt versioneras med ett `proto_version`-fält i handskakningen.

## Första meddelandet: `ServerHello` (fryst format)

Reläet skickar alltid först `ServerHello { proto_version, latest_host_version, challenge }`. De två första fälten ändras **aldrig** och flyttas aldrig. Nya fält får bara läggas till sist. En host i vilken version som helst kan alltså läsa senaste version, uppdatera från GitHub och ansluta igen, även om reläet har ett nyare protokoll. Testet `server_hello_prefix_is_frozen` vaktar detta.

## Signaturer

Varje signerad sak har ett eget prefix (`crates/proto/src/sign.rs`), så en signatur aldrig kan återanvändas som en annan typ:

| Vad | Prefix | Signeras av |
|---|---|---|
| `ClientCert` (alla fält utom signaturen, inklusive roll) | `voiddesk-client-cert-v1` | Operatörs-CA |
| Godkänd hostnyckel | `voiddesk-host-key-approval-v1` | Operatörs-CA |
| Svar på reläets utmaning | `voiddesk-relay-challenge-v1` | Klient- eller hostnyckel |
| Spärrlista | `voiddesk-revocations-v1` | Operatörs-CA |
| `RelayConfig` | `voiddesk-relay-config-v1` | Rotnyckel |
| Release-manifest | `voiddesk-release-manifest-v1` | Rotnyckel |

Signaturer är alltid exakt 64 byte (Ed25519).

## Host ↔ relä (kontrollkanal)

| Meddelande | Riktning | Innehåll |
|---|---|---|
| `HostHello` | host → relä | host-ID, publik nyckel, signatur över utmaning, host-version |
| `Presence` | host → relä | varje minut: `LastActive` (Now / MinutesAgo / Hidden), avrundad på hosten till 1, 2, 5, 10, 15, 30 min, hela timmar, hela dagar |
| `Refused` | relä → host | anslutningen nekas, med felkod **och senaste host-version** så att en gammal host kan uppdatera sig |
| `SessionOffer` | relä → host | en klient vill ansluta: klientcertifikat, sessions-ID |
| `UpdateAvailable` | relä → host | bara versionsnummer. Hosten hämtar manifest (signerat: produkt, arkitektur, version, sha256, lägsta version) och fil från sin inbyggda GitHub Releases-adress. |
| `RelayConfig` | relä → host | reläadresser + relä-identitet, signerat av roten, med löpnummer |

## Klient ↔ relä

| Meddelande | Riktning | Innehåll |
|---|---|---|
| `OperatorLogin` | klient → relä | klientcertifikat, signatur över utmaning, TOTP |
| `HostList` | relä → klient | per host: ID, signerad hostnyckel, online, `last_seen`, `last_active`, version (systeminfo hämtas end-to-end från hosten) |
| `PresenceChanged` | relä → klient | push när en host går online/offline |
| `Connect` | klient → relä | host-ID, önskat sessionsslag (control / view / terminal) |
| `Enroll` | ny klient → relä | publik nyckel, enhetsnamn. Hamnar i reläets historik som "New client wants access". |
| `RelayLog` | relä → klient | händelser: enroll, misslyckade inloggningar, sessioner, online/offline, uppdateringar |
| `Login` / roller | klient → relä | `ClientCert` har `role` (Admin eller Helper). Reläet svarar `Forbidden` om en Helper skickar adminmeddelanden (AcceptClient, AcceptHost, Block, Unblock, PublishRevocations, FetchLog). |
| `AcceptClient` | klient → relä | certifikat för en ny klient, signerat med rotnyckeln lokalt |
| `Block` / `Unblock` | klient → relä | klientnyckel eller IP |
| `AcceptHost` | klient → relä | godkänn en väntande host så att den syns i adressboken |
| `AddRequest` | klient → relä → host | "Ask to be added": klient-ID, nyckel, enhetsnamn. Hosten avvisar den om en session pågår. |
| `RevocationList` | relä → host | spärrade klientnycklar, löpnummer, giltig till (7 dagar), signerat av operatörs-CA:n |
| `Enroll` / `AcceptHost` | — | kräver att Robin skriver in en 6-siffrig kod, kontrollerad med SPAKE2 (se security.md) |
| `RejectHost` | klient → relä | admin: ta bort en väntande host (skickas efter 10 s Undo) |

## Klient ↔ host (inuti Noise, reläet ser bara krypterade ramar)

Kanaler (multiplexade): `control`, `video`, `audio`, `input`, `clipboard`, `files`, `terminal`. Ingen chatt.

| Meddelande | Kanal | Innehåll |
|---|---|---|
| `Auth` | control | PAKE-meddelanden (när klienten inte är betrodd) |
| `Pair` / `PairResult` / `PairFailed` | control | parning av ny host: SPAKE2 med koden från installern, sedan läge (Direct / Approve login) eller antal försök kvar |
| `Approval` | control | väntar / godkänd med behörigheter (skärm alltid, mus+tangentbord, filer, systemljud) / nekad / timeout (30 s) |
| `StreamConfig` | control | optimize (auto/speed/balanced/quality), fps (15/30/60/auto), max bitrate, vald skärm, ljud på/av |
| `VideoFrame` | video | codec, nyckelbild ja/nej, skärm, tid, `frag`/`frags` (bilder större än 4 MB delas upp), data |
| `Cursor` | video | position, form (vid ändring) |
| `Stats` | control | RTT, förlust, faktisk fps, bitrate, codec |
| `AudioFrame` | audio | Opus-ram (bara om användaren kryssat i "hear system audio") |
| `Key`/`Mouse` | input | scankod, upp/ner, knappar, scroll |
| `SystemInfo` | control | Windows-version, uptime, disk, väntande uppdateringar |
| `Disconnect` | control | orsak (operatör / användare / timeout / fel) |

Felkoder och exakta format beskrivs här när de implementeras.
