# Arkitektur

```
[Klient (Robin)] ──TLS──►  [Relä, Docker, publikt]  ◄──TLS── [Host (Windows-tjänst)]
        └──────────── Noise-session, end-to-end ────────────┘
```

Både klient och host ansluter **utåt** till reläet på dess IP/värdnamn och port (standard **51981**, TCP + UDP). Användaren behöver aldrig öppna portar. Det är bara reläets server som behöver ha port 51981 öppen.

## Komponenter

### Relä (`crates/relay`)
- Rust, tokio. Körs i Docker och lyssnar på port 51981. TLS sköts av reläet självt (rustls) med en egen nyckel som klient och host har låst fast (pinnat) vid installation. Det fungerar med ren IP-adress, utan domännamn.
- **Historik**: loggar nya klienter som vill ha åtkomst, misslyckade inloggningar, sessioner, online/offline och uppdateringar. Visas i klientens flik Relay log med **Accept** (signera klienten med rotnyckeln lokalt hos Robin och ladda upp certifikatet) och **Block** (spärra klientnyckel eller IP).
- Ansvar:
  - Registrera hostar (host-ID ↔ hostens publika nyckel).
  - Närvaro: online/offline, `last_seen`, `last_active` avrundad på hosten (om användaren tillåter).
  - Autentisera operatörer (klientcertifikat signerat av rotnyckeln + TOTP).
  - Koppla ihop klient och host och vidarebefordra krypterade ramar. Reläet kan inte läsa innehållet.
  - Meddela hostar (och klienten) när en ny host-version finns på **GitHub Releases**. Reläet lagrar och delar aldrig ut installationsfiler.
  - Rate limiting på inloggning och anslutningsförsök.
- Lagring: SQLite i en Docker-volym, plus en mapp för release-filer.

### Host (`crates/host`)
- **Tjänst** (SYSTEM): håller anslutningen till reläet, hanterar uppdateringar och inställningar, startar agenten.
- **Agent** (i användarens session, startas av tjänsten): skärmfångst, input, systemljud (WASAPI loopback, Opus), notisbanner, godkännanderuta, fältikon. Ingen chatt.
- Vid låsskärm/UAC flyttar tjänsten agenten till den säkra skrivbordsytan (Winlogon) så att fjärrstyrningen fungerar även där.
- Skärmfångst: DXGI Desktop Duplication. Kodning: H.264 via Media Foundation (hårdvara), med mjukvarureserv.
- Input: `SendInput`. Ctrl+Alt+Del: `SendSAS` från tjänsten.
- Inställningar i `%ProgramData%\VoidDesk\` med rättigheter så att bara administratörer kan ändra dem.

### Klient (`crates/client`)
- Skrivbordsprogram för Robin. Flikar: **Computers / Relay log / Settings** (Relay log får en badge när något väntar på Accept). Ingen Files-flik: filer skickas bara via Send files i sessionen.
- Datorlistan: favoriter fästa överst. Under namnet visas en grå rad med "Active 2 min ago · anteckning". Offline-datorer är nedtonade och visar "Last online …". ⋯-menyn per rad innehåller redigera anteckning, favorit och "Remove from list" (med Undo i 10 s).
- Anteckningar, favoriter, borttagna rader och sessionsinställningar per dator (fps, optimize, monitor) sparas lokalt och krypterat i klienten, aldrig på reläet.
- Avkodar video med hårdvaran, fångar systemtangenter (Win, Alt+Tab) när fönstret har fokus. Höger Ctrl släpper fångsten.
- GUI: **Tauri** (samma för host och klient). Gränssnittet är HTML/CSS enligt mockup/ (mörkt tema). Video visas i sessionsfönstret via canvas + WebCodecs.

### Admin-verktyg (`crates/admin`)
`voiddesk-admin` körs på Robins dator med rotnyckeln:
- `init-root` – skapa rotnyckeln (offline, med backup-instruktion).
- `init-operator-ca` – skapa operatörs-CA:n, signerad av roten.
- `sign-release` – signera en host-release med roten och ladda upp den till reläet.
- `relay-config` – signera nya reläadresser/relä-identitet med roten.
- Klienter, hostar och spärrlistor signeras av operatörs-CA:n direkt i klienten, efter att Robin skrivit in en 6-siffrig kod (SPAKE2, se security.md).

## Nycklar och förtroende

| Nyckel | Var | Används till |
|---|---|---|
| Rotnyckel (Ed25519) | Strikt offline (USB) | Signerar host-releaser, operatörs-CA:n och `RelayConfig`. Dess publika del är inbyggd i hosten och reläet. |
| Operatörs-CA (Ed25519) | Robins dator, lösenordsskyddad | Signerar klientcertifikat, godkända hostnycklar och spärrlistor. |
| Klientnyckel (X25519/Ed25519) | Robins dator, lösenordsskyddad | Identitet i Noise-sessionen och mot reläet. |
| Hostnyckel (X25519/Ed25519) | Hosten, skapas vid installation | Identitet mot reläet och i Noise-sessionen. Klienten låser fast nyckeln första gången. |
| Relä-identitet | Reläet, krypterad med `data_key` | Signerar reläets TLS-certifikat. Dess fingeravtryck låses fast i klient och host och kan bytas via `RelayConfig`. Adressen skrivs in. Hur identiteten kontrolleras vid första kontakten är en öppen fråga. |

## Åtkomst per klient (på hosten)

Hosten håller en lista över klienter (identifierade av sin nyckel) med status:

| Status | Krav för att ansluta |
|---|---|
| Okänd (standard) | Signerad klient + ID + rätt lösenord (PAKE) + användaren klickar Allow |
| Trusted · Approve login | Signerad klient + användaren klickar Allow |
| Trusted · Direct | Signerad klient, inget godkännande |
| Blocked | Nekas direkt, ingen ruta visas |

Varje klient har ett eget **klient-ID**. Hosten hanterar klienter så här:
- **Home**: ID (på en rad, kopiera) och engångslösenord (kopiera, förnya). Under dem "Unattended access: N keys ›", som fälls ut till listan över tillagda klienter: enhetsnamn, fingeravtryck, läge (Direct / Approve login / Blocked) och ta bort. Ingen global "Ask before control", och ingen historiklista.
- **Lägga till**: med klient-ID + inskriven kod (inte genom att klistra in ett fingeravtryck), via klientens "Ask to be added", eller vid installationen (se nedan).
- **Ta bort**: gäller direkt, avslutar en pågående session från den klienten och visar Undo i 10 s. Ingen bekräftelse.

En klient kan skicka **Ask to be added** när ingen session pågår. Användaren väljer Add (med Approve login eller Direct), Not now eller Block.

| Åtgärd | Vem får |
|---|---|
| Block, Deny, Disconnect, Not now | Alla användare på datorn |
| Lägga till/ta bort nyckel, Unblock, ändra läge | Admin, och bara när ingen session pågår |
| Fjärrterminal på/av, systemljud på/av, reläadress, autostart | Admin, och bara när ingen session pågår |

Gäller alltid:
- Bara engångslösenord. Ett nytt skapas efter varje session och efter 3 fel.
- Banner med namn, tid och **Disconnect** så länge en session pågår. Ram runt skärmen.
- Godkännanderutan: "See my screen" är alltid med (Required). Valbara: styra mus och tangentbord, skicka och ta emot filer, höra systemljud (ikryssad som standard, går att kryssa ur vid varje förfrågan, och visas bara om "Share system audio" är på i hostens inställningar). Decline / Accept utan förvald knapp och med 1 s fördröjning. Nekas automatiskt efter 30 s, och har länken "Block this client".
- Det går aldrig att ändra hostens åtkomst från klienten.
- Fjärrterminal (PowerShell) är av tills admin slår på den.

Se även [security.md](security.md).

## Installation och ihopparning av en ny host

**Installern** är en fil, `VoidDesk-Host-Setup.exe`, byggd med Tauri/NSIS i CI. Den är osignerad tills vidare, så SmartScreen visar "Unknown publisher". Tyst installation (`/S`) är bra att ha. Installern körs som administratör och:
1. installerar tjänsten och agenten, och registrerar hosten på reläet. Reläets adress **skrivs in** i installern (port 51981 om ingen anges). Fingeravtrycket är tills vidare inbakat vid bygget (öppen fråga);
2. visar sist en skärm med **Host ID** och en **kod på 6 siffror**, plus kryssrutan *"Let Robin connect without asking"* (namnet är inbakat vid bygget). Kryssrutan är av som standard.

**Robins klient** (bara Admin-roll) visar ett kort överst i My computers:
*"New computer MAMMA-LAPTOP wants to join · [kod: ___ ___] · Accept / Reject"*.
Robin får koden per telefon, skriver in den och klickar Accept. Ett klick gör allt:
1. klienten startar en parningssession (`SessionKind::Pairing`) och kör SPAKE2 med koden mot hosten;
2. lyckas den signeras hostens nyckel och skickas `AcceptHost` till reläet, och hosten syns i listan;
3. hosten lägger till Robins klient med läget **Direct** om kryssrutan var ikryssad, annars **Approve login** (användaren klickar Allow varje gång, men inget lösenord behövs). Skälet till Approve login: Robin har bevisligen parat datorn själv, men användaren behåller kontrollen över varje session.

Fel kod: kortet visar "Wrong code, N tries left". Efter 3 fel visar hosten en ny kod.
**Reject** tar bort den väntande hosten. Undo visas i 10 s, och `RejectHost` skickas först när tiden gått ut.
Den väntande hosten syns också i Relay log, men där behöver man inte göra något.

Mockupen visar ännu inte kortet eller installerns skärmar.

## Kryptering

1. Klient ↔ relä och host ↔ relä: TLS 1.3 med fastlåst (pinnad) relänyckel.
2. Klient ↔ host: Noise `XX` (crate `snow`) med båda sidors statiska nycklar. För okända klienter körs dessutom en PAKE (SPAKE2) bunden till Noise-handskakningens hash. Lösenordet lämnar aldrig datorn.
3. Reläet ser bara: vem som pratar med vem, när och hur mycket data.

## Bildström

- Optimize for: **Auto** (standard, anpassar bitrate och upplösning efter mätt RTT och förlust), **Speed**, **Balanced**, **Quality**. Frame rate: **15 / 30 / 60 / Auto** (Auto som standard). Valen sparas per dator.
- Alla fönster (klient, host, session) använder samma mörka tema. I sessionen fyller skärmen hela ytan. Ljudknappen öppnar "Remote audio" (mute/unmute, volym 0–100 %, standard 70 %, bara lokal uppspelning, sparas per dator). En statuspill (Mbit/s | ms | fps | läge) fälls ut till en panel med hastighetsgraf, codec och valen ovan. "End session" avslutar direkt utan bekräftelse.
- Bara ändrade delar av skärmen kodas när bilden står still. Muspekaren skickas separat (form + position) så att den alltid är responsiv.
- Transport: QUIC (crate `quinn`) där det går, med reserv till WebSocket över TLS (TCP) när UDP blockeras. Se öppna frågor i roadmap.
