# Protokoll (utkast)

Delade typer ligger i `crates/proto` (`relay.rs`, `session.rs`, `frame.rs`, `ids.rs`, `sign.rs`, `blobs.rs`). Ramning: 4 byte längd (big-endian) + postcard, max 4 KB före inloggning och 4 MB efter. Serialisering: `postcard` (kompakt, serde). Allt versioneras med ett `proto_version`-fält i handskakningen.

**Variantordningen är en del av formatet.** postcard skickar en enum-variant som ett index. Nya varianter läggs därför bara till **sist** i en enum, aldrig i mitten. För de meddelanden en gammal host måste förstå (`HostToRelay::Hello`, `RelayToHost::Refused`, `RelayToHost::UpdateAvailable`) vaktas det av testet `old_host_variants_are_frozen`.

**Typer i stället för strängar:** enhetsnamn är `DeviceName` (1–64 tecken, inga kontrolltecken, osynliga tecken eller tecken som vänder textriktningen, så att ett namn inte kan förklä sig till ett annat). Det kontrolleras redan när meddelandet avkodas. IP-adresser är `IpAddr`. Publika nycklar är typen `PublicKey` (Ed25519), som inte kan blandas ihop med råa byte eller Noise-nycklar.

## Första meddelandet: `ServerHello` (fryst format)

Reläet skickar alltid först `ServerHello { proto_version, latest_host_version, challenge }`. De två första fälten ändras **aldrig** och flyttas aldrig. Nya fält får bara läggas till sist. En host i vilken version som helst kan alltså läsa senaste version, uppdatera från GitHub och ansluta igen, även om reläet har ett nyare protokoll. Testet `server_hello_prefix_is_frozen` vaktar detta.

### Förslag: RelayConfig vid första kontakt (inte beslutat, inte byggt)

Adressen skrivs in, och bara rotnyckelns publika del är inbakad. Hosten och klienten litar på reläet om det kan visa en rotsignerad `RelayConfig` som stämmer med nyckeln i TLS-anslutningen. Inget fingeravtryck behöver skrivas in.

1. `ServerHello` får ett nytt fält **sist**: `relay_config: Option<SignedBlob>`. De två frysta fälten ändras inte. Fältet bör läggas till före första releasen, för en ny läsare kan inte avkoda ett äldre, kortare `ServerHello`.
2. ~~Innehållet i `RelayConfig` måste definieras.~~ **Gjort:** `blobs::RelayConfig { seq, addresses, relay_identity }`.
3. TLS-kontrollen godtar tillfälligt en okänd nyckel vid första kontakten. Direkt efter `ServerHello` kontrolleras rotsignaturen, och att `RelayConfig` innehåller **den relä-identitet som TLS-anslutningen faktiskt använde**. Stämmer det inte stängs anslutningen. Inget skickas före det: ingen `Hello`, ingen signatur, ingen TOTP. Sedan låses identiteten fast.
4. Den inskrivna adressen behöver inte finnas i listan (t.ex. en LAN-adress). Det är nyckeln som kontrolleras, inte adressen.
5. **Gammal config:** vid första kontakten finns inget sparat löpnummer, så en äldre `RelayConfig` för en läckt relä-nyckel skulle godtas. Motåtgärd: ett lägsta löpnummer sätts in vid bygget.
6. **Start av ett nytt relä:** relä-identiteten skapas vid första starten, Robin signerar `RelayConfig` med rotnyckeln och importerar filen på servern. Det kan inte göras via klienten, eftersom den också behöver `RelayConfig` för att ansluta.
7. ~~Extra skydd: `challenge_bytes` bör täcka relä-identiteten.~~ **Gjort:** `challenge_bytes(challenge, relay_identity)` täcker fingeravtrycket för den relä-nyckel som TLS-anslutningen visade.

Saknas också i dag: ett eget prefix (`BlobKind`) och ett meddelande för en **rotsignerad operatörs-CA**. Det behövs om operatörs-CA:n ska kunna bytas ut utan att hostarna installeras om.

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

Signaturer är alltid exakt 64 byte (Ed25519). Inget prefix är början på ett annat (testet `prefixes_are_prefix_free`).

### Innehåll i signerade blobbar (`blobs.rs`)

| Typ | Fält | Signeras av |
|---|---|---|
| `Revocations` | `seq`, `valid_until`, `revoked: Vec<PublicKey>` | Operatörs-CA |
| `RelayConfig` | `seq`, `addresses`, `relay_identity` (fingeravtryck) | Rotnyckel |
| Release-manifest | ännu inte definierat (bestäms med `voiddesk-admin sign-release`) | Rotnyckel |

Den som tar emot en blob sparar högsta `seq` den har godtagit och avvisar allt som är lägre eller lika, så att en gammal giltig blob inte kan spelas upp igen. `SignedBlob::signed_bytes::<T>()` ger exakt de byte som signaturen ska kontrolleras mot, och `decode_verified::<T>()` anropas först efter kontrollen.

## Sessionsflöde (klient ↔ relä ↔ host)

1. Klienten skickar `Connect { host, kind }`.
2. Reläet skickar `SessionOffer { session, client, kind }` till hosten, med ett nytt slumpat `SessionId`.
3. Hosten svarar `SessionAccept { session }` eller `SessionDecline { session, code }` (t.ex. `Busy` om en session pågår, `Declined` om nyckeln är spärrad). Användarens Allow/Deny kommer senare, inuti Noise (`Approval`).
4. Vid accept får klienten `SessionReady { host, session }`, annars `SessionDeclined { host, code }`.
5. Båda sidor skickar `SessionData { session, data }`. Klienten startar Noise-handskakningen. Varje `data` är **exakt ett Noise-meddelande, högst 65 535 byte** (`frame::NOISE_MAX_MSG`). Reläet stänger sessionen om det är större och skickar annars vidare utan att röra innehållet.
6. Den som avslutar skickar `SessionEnd { session }`. Reläet säger till den andra sidan med `SessionEnded { session }` och glömmer sessionen.

### Ramning inuti Noise

Noise tillåter högst 65 535 byte per meddelande, varav 16 byte är autentiseringstagg. Därför är Noise en **byteström**: varje `SessionMsg` ramas med samma `frame::encode` som ovan (4 MB-gräns), den ramade strömmen delas i bitar om högst `frame::NOISE_MAX_PLAINTEXT` (65 519) byte, och varje bit krypteras som ett Noise-meddelande (`frame::noise_chunks`). Mottagaren dekrypterar och matar in klartexten i en `FrameDecoder`.

Bara en kodad videobild som är större än 4 MB delas dessutom upp med `frag`/`frags`. Högst `MAX_FRAGS` (16) delar, alltså högst 64 MB per bild. Delarna hör ihop via `(monitor, timestamp_us)`, och en ofullständig bild kastas när en nyare tidsstämpel kommer för samma skärm. `VideoFrame::validate()` kontrollerar `1 <= frags <= MAX_FRAGS` och `frag < frags`.

## Host ↔ relä (kontrollkanal)

| Meddelande | Riktning | Innehåll |
|---|---|---|
| `HostHello` | host → relä | host-ID, publik nyckel, signatur över utmaning, host-version |
| `Presence` | host → relä | varje minut: `LastActive` (Now / MinutesAgo / Hidden), avrundad på hosten till 1, 2, 5, 10, 15, 30 min, hela timmar, hela dagar |
| `Refused` | relä → host | anslutningen nekas, med felkod **och senaste host-version** så att en gammal host kan uppdatera sig |
| `SessionOffer` | relä → host | en klient vill ansluta: klientcertifikat, sessions-ID |
| `SessionAccept` / `SessionDecline` | host → relä | öppna röret för Noise, eller neka direkt med felkod |
| `SessionData` / `SessionEnd` | båda håll | ett Noise-meddelande / avsluta (se Sessionsflöde) |
| `UpdateAvailable` | relä → host | bara versionsnummer. Hosten hämtar manifest (signerat: produkt, arkitektur, version, sha256, lägsta version) och fil från sin inbyggda GitHub Releases-adress. |
| `RelayConfig` | relä → host | reläadresser + relä-identitet, signerat av roten, med löpnummer |

## Klient ↔ relä

| Meddelande | Riktning | Innehåll |
|---|---|---|
| `OperatorLogin` | klient → relä | klientcertifikat, signatur över utmaning, TOTP |
| `HostList` | relä → klient | per host: ID, signerad hostnyckel, online, `last_seen`, `last_active`, version (systeminfo hämtas end-to-end från hosten) |
| `PresenceChanged` | relä → klient | push när en host går online/offline |
| `Connect` | klient → relä | host-ID, önskat sessionsslag (control / view / terminal) |
| `SessionReady` / `SessionDeclined` | relä → klient | hosten tog emot (sessions-ID) eller nekade (felkod) |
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

Kanaler (multiplexade): `control`, `video`, `audio`, `input`, `clipboard`, `files`, `terminal`. Ingen chatt. Meddelanden för `files` och `terminal` är inte definierade än.

| Meddelande | Kanal | Innehåll |
|---|---|---|
| `Auth` | control | PAKE-meddelanden (när klienten inte är betrodd) |
| `Pair` / `PairResult` / `PairFailed` | control | parning av ny host: SPAKE2 med koden från installern, sedan läge (Direct / Approve login) eller antal försök kvar |
| `Approval` | control | väntar / godkänd med behörigheter (skärm alltid, mus+tangentbord, filer, systemljud) / nekad / timeout (30 s) |
| `StreamConfig` | control | optimize (auto/speed/balanced/quality), fps (15/30/60/auto), max bitrate, vald skärm, ljud på/av |
| `VideoFrame` | video | codec, nyckelbild ja/nej, skärm, tid, `frag`/`frags` (bilder större än 4 MB delas upp, högst 16 delar), data |
| `Cursor` | video | position, form (vid ändring) |
| `Stats` | control | RTT, förlust, faktisk fps, bitrate, codec |
| `AudioFrame` | audio | Opus-ram (bara om användaren kryssat i "hear system audio") |
| `Key`/`Mouse` | input | scankod, upp/ner, knappar, scroll |
| `SystemInfo` | control | Windows-version, uptime, disk, väntande uppdateringar |
| `Disconnect` | control | orsak (operatör / användare / timeout / fel) |

Felkoder och exakta format beskrivs här när de implementeras.
