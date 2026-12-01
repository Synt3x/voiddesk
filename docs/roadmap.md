# Roadmap

## MVP (version 1)

Grund:
- [x] `proto`: meddelanden, ramning, ID:n, signaturprefix, roller, fryst `ServerHello`
- [x] `proto`: sessionsflöde via reläet, Noise-ramning, validerade enhetsnamn, blobbinnehåll (granskning 2026-12-01)
- [ ] Relä i Docker: registrering, närvaro, operatörsinloggning (nyckel + TOTP), vidarebefordran
- [ ] CI: `cargo fmt --check`, `clippy`, `test`, `cargo audit`/`deny` och secret scanning (gitleaks) på varje push
- [ ] Release-CI på taggar: `VoidDesk-Host-Setup.exe` (Tauri/NSIS), `client.exe`, `relay.exe`, publik relä-image på ghcr, utkast till release (manifest signeras lokalt)
- [ ] Ihopparning av ny host: kod i installern, kort i klienten, SPAKE2, kryssruta för Direct
- [ ] Host som tjänst + agent, autostart som går att stänga av (admin)
- [ ] Klient: adressbok, grupper, online/offline, senast online, senast aktiv
- [ ] Skärmbild, mus, tangentbord, end-to-end-kryptering
- [ ] Åtkomst per klient (Password + accept / Approve login / Direct / Blocked), godkännanderuta, banner med Disconnect, ram runt skärmen
- [ ] Nyckelhierarki (rot offline + operatörs-CA), kodjämförelse vid enroll/ny host, spärrlista med löpnummer
- [ ] A/B-uppdatering med automatisk återgång
- [ ] Reläadressen skrivs in i installern och i klienten (inte inbakad), med kontroll av reläets identitet innan något skickas (se öppna frågor)
- [ ] Avinstallation av hosten: tar bort tjänst, agent, nycklar och `%ProgramData%\VoidDesk`, och meddelar reläet och klienten att hosten är borta
- [ ] Testplan för varje release: Windows 10 och 11, låsskärm, UAC, omstart och återanslutning, uppdatering och återgång, UDP blockerat
- [ ] Integritet: samtycke vid installation (delning av aktivitet), "Clear history" på hosten
- [ ] Engångslösenord, klienter via ID, "Ask to be added"
- [ ] Signerade host-uppdateringar via GitHub Releases (reläet meddelar bara)
- [ ] Kvalitet: Optimize for Speed / Balanced / Quality, frame rate 15 / 30 / 60 / Auto, statuspill med hastighetsgraf

Valda tillägg:
- [ ] Urklipp och filöverföring
- [ ] Flera skärmar
- [ ] Omstart + automatisk återanslutning (även till inloggningsskärmen)
- [ ] Sessionslogg (ingen chatt)
- [ ] Favoriter, "Remove from list" med Undo, sessionsinställningar per dator
- [ ] Systemljud som inställning (på som standard, kan kryssas ur per förfrågan)
- [ ] Systeminfo i listan (Windows-version, disk, uptime, väntande uppdateringar)
- [ ] Endast titta (view-only)
- [ ] Fjärrterminal (PowerShell utan skärmbild), av tills admin slår på den

## Senare

- Direktanslutning (P2P via hole punching) för lägre latens, reläet som reserv
- "Notify me when it comes online" i klienten
- Wake-on-LAN via en annan host i samma nätverk
- Kör kommando/skript på flera hostar samtidigt
- Svenska som andra språk
- Uppdatering av `client.exe` (blir ett GitHub-ärende när repot är pushat)

## Öppna frågor

- **Transport**: QUIC med WebSocket-reserv (rekommenderat för realtid) eller bara WebSocket i första versionen.
- **Kodsignering** (Authenticode): rekommenderas längre fram så att SmartScreen slutar varna. Installern kommer från GitHub (beslutat).
- **Push till GitHub**: repot är `github.com/Synt3x/voiddesk` (relä-image `ghcr.io/synt3x/voiddesk-relay`). Remote läggs till och pushas först när Robin sagt ja.
- **Server** för reläet: vilken maskin och IP? (port 51981 bestämd)
- **Reläets identitet vid första kontakt**: adressen skrivs in (beslutat), men fingeravtrycket sätts fortfarande in vid bygget. Det får inte bli "lita på första kontakten". Förslag, inte beslutat: bara rotnyckelns publika del är inbakad, och reläet visar upp sin rotsignerade `RelayConfig` i `ServerHello`. Se "Förslag: RelayConfig vid första kontakt" i protocol.md.
- **Spärrlistans giltighetstid (7 dagar)**: klienten signerar bara om listan medan den är öppen. En vecka utan att öppna klienten (semester) gör alla Direct-hostar till Approve login, och i ett tomt hus kan ingen godkänna. Förslag: 30 dagar, men då kan en spärrad nyckel användas längre om ett övertaget relä håller inne listan. Inte beslutat.
- **Förlorad telefon (TOTP)**: hur Robin loggar in igen är inte bestämt.
- **Förlorad operatörs-CA** (ligger på samma dator som klienten): behöver en offline-backup, eller en ersättare signerad av rotnyckeln. Annars kan nya klienter, hostar och spärrlistor inte signeras. Inte bestämt. En rotsignerad ersättare kräver något nytt i protokollet (se protocol.md).

## Risker

| Risk | Konsekvens | Åtgärd |
|---|---|---|
| Osignerad installer | Användaren får varningar, Defender kan blockera | Kodsigneringscertifikat, eller tydlig installationsguide |
| Rotnyckeln tappas bort | Inga host-uppdateringar, ingen ny `RelayConfig`, ingen ny operatörs-CA | Offline-backup (se operations.md) |
| Operatörs-CA:n tappas bort (t.ex. datorn går sönder) | Inga nya klienter, hostar eller spärrlistor, och Direct blir Approve login när listan går ut | Offline-backup eller rotsignerad ersättare (öppen fråga) |
| UDP blockerat hos användaren | Sämre realtid | WebSocket-reserv |
| Windows-uppdatering ändrar säkra skrivbordet | Låsskärm/UAC slutar fungera | Testa på Windows 10 och 11 inför varje release |
