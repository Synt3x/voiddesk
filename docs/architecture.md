# Arkitektur

```
[Klient (Robin)] ──TLS──►  [Relä, Docker, publikt]  ◄──TLS── [Host (Windows-tjänst)]
        └──────────── Noise-session, end-to-end ────────────┘
```

Både klient och host ansluter **utåt** till reläet (port 443). Användaren behöver aldrig öppna portar.

## Komponenter

### Relä (`crates/relay`)
- Rust, tokio. Körs i Docker bakom en TLS-terminering (Caddy med Let's Encrypt).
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
| TLS-certifikat | Reläet (Caddy) | Transportkryptering till reläet. |

## Åtkomstlägen (på hosten)

| Läge | Krav för att ansluta |
|---|---|
| 1. ID + lösenord + godkänn | Signerad klient + rätt lösenord (PAKE) + användaren klickar Allow |
| 2. Godkänn | Signerad klient + användaren klickar Allow |
| 3. Direkt | Signerad klient **och** klientens nyckel finns i hostens lista över betrodda klienter |

Gäller alltid:
- Banner med namn, tid och **Disconnect** så länge en session pågår. Ram runt skärmen.
- Godkännanderutan nekar automatiskt efter 30 s.
- Bara administratör på datorn kan byta läge, sätta fast lösenord eller ta bort betrodda klienter.
- Sessionslogg på hosten (vem, när, hur länge, typ av session).

## Kryptering

1. Klient ↔ relä och host ↔ relä: TLS 1.3.
2. Klient ↔ host: Noise `XX` (crate `snow`) med båda sidors statiska nycklar. I läge 1 körs dessutom en PAKE (SPAKE2) bunden till Noise-handskakningens hash. Lösenordet lämnar aldrig datorn.
3. Reläet ser bara: vem som pratar med vem, när och hur mycket data.

## Bildström

- Lägen: **Auto** (anpassar bitrate/upplösning efter mätt RTT och förlust), **Speed**, **Balanced**, **Quality**. 30 eller 60 fps.
- Bara ändrade delar av skärmen kodas när bilden står still. Muspekaren skickas separat (form + position) så att den alltid är responsiv.
- Transport: QUIC (crate `quinn`) där det går, med reserv till WebSocket över TLS (TCP) när UDP blockeras. Se öppna frågor i roadmap.
