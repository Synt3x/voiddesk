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
  - Närvaro: online/offline, `last_seen`, grov `last_active` (om användaren tillåter).
  - Autentisera operatörer (klientcertifikat signerat av rotnyckeln + TOTP).
  - Koppla ihop klient och host och vidarebefordra krypterade ramar. Reläet kan inte läsa innehållet.
  - Lagra host-releaser med signatur, nedladdningssida för senaste versionen.
  - Rate limiting på inloggning och anslutningsförsök.
- Lagring: SQLite i en Docker-volym, plus en mapp för release-filer.

### Host (`crates/host`)
- **Tjänst** (SYSTEM): håller anslutningen till reläet, hanterar uppdateringar och inställningar, startar agenten.
- **Agent** (i användarens session, startas av tjänsten): skärmfångst, input, notisbanner, godkännanderuta, fältikon, chatt.
- Vid låsskärm/UAC flyttar tjänsten agenten till den säkra skrivbordsytan (Winlogon) så att fjärrstyrningen fungerar även där.
- Skärmfångst: DXGI Desktop Duplication. Kodning: H.264 via Media Foundation (hårdvara), med mjukvarureserv.
- Input: `SendInput`. Ctrl+Alt+Del: `SendSAS` från tjänsten.
- Inställningar i `%ProgramData%\VoidDesk\` med rättigheter så att bara administratörer kan ändra dem.

### Klient (`crates/client`)
- Skrivbordsprogram för Robin. Adressbok, grupper, online-status, sessioner.
- Avkodar video med hårdvaran, fångar systemtangenter (Win, Alt+Tab) när fönstret har fokus. Höger Ctrl släpper fångsten.
- GUI-ramverk: **ej beslutat** (se roadmap, öppna frågor).

### Admin-verktyg (`crates/admin`)
`voiddesk-admin` körs på Robins dator med rotnyckeln:
- `init-root` – skapa rotnyckeln (lösenordsskyddad fil, med backup-instruktion).
- `sign-client` – signera en operatörsklients publika nyckel.
- `sign-release` – signera en host-release och ladda upp den till reläet.

## Nycklar och förtroende

| Nyckel | Var | Används till |
|---|---|---|
| Rotnyckel (Ed25519) | Offline hos Robin | Signerar klientcertifikat och host-releaser. Dess publika del är inbyggd i hosten och reläet. |
| Klientnyckel (X25519/Ed25519) | Robins dator, lösenordsskyddad | Identitet i Noise-sessionen och mot reläet. |
| Hostnyckel (X25519/Ed25519) | Hosten, skapas vid installation | Identitet mot reläet och i Noise-sessionen. Klienten låser fast nyckeln första gången. |
| Relänyckel (TLS) | Reläet, Docker-volym | Transportkryptering. Dess fingeravtryck låses fast i klient och host. |

## Åtkomst per klient (på hosten)

Hosten håller en lista över klienter (identifierade av sin nyckel) med status:

| Status | Krav för att ansluta |
|---|---|
| Okänd (standard) | Signerad klient + ID + rätt lösenord (PAKE) + användaren klickar Allow |
| Trusted · Approve login | Signerad klient + användaren klickar Allow |
| Trusted · Direct | Signerad klient, inget godkännande |
| Blocked | Nekas direkt, ingen ruta visas |

Hostens flik **History** visar varje klient med senaste händelse och knapparna **Block** / **Trust**. En betrodd klient växlar mellan Approve login och Direct.

| Åtgärd | Vem får |
|---|---|
| Block, Deny, Disconnect | Alla användare på datorn |
| Trust, Unblock, byta till Direct, ta bort betrodd | Bara administratör |
| Fast lösenord, reläadress, autostart | Bara administratör |

Gäller alltid:
- Banner med namn, tid och **Disconnect** så länge en session pågår. Ram runt skärmen.
- Godkännanderutan nekar automatiskt efter 30 s och har länken "Block this client".
- Det går aldrig att ändra hostens åtkomst från klienten.

## Kryptering

1. Klient ↔ relä och host ↔ relä: TLS 1.3 med fastlåst (pinnad) relänyckel.
2. Klient ↔ host: Noise `XX` (crate `snow`) med båda sidors statiska nycklar. För okända klienter körs dessutom en PAKE (SPAKE2) bunden till Noise-handskakningens hash. Lösenordet lämnar aldrig datorn.
3. Reläet ser bara: vem som pratar med vem, när och hur mycket data.

## Bildström

- Lägen: **Auto** (anpassar bitrate/upplösning efter mätt RTT och förlust), **Speed**, **Balanced**, **Quality**. 30 eller 60 fps.
- Bara ändrade delar av skärmen kodas när bilden står still. Muspekaren skickas separat (form + position) så att den alltid är responsiv.
- Transport: QUIC (crate `quinn`) där det går, med reserv till WebSocket över TLS (TCP) när UDP blockeras. Se öppna frågor i roadmap.
