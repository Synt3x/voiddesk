# Roadmap

## MVP (version 1)

Grund:
- [x] `proto`: meddelanden, ramning, ID:n, signaturprefix, roller, fryst `ServerHello`
- [x] `proto`: sessionsflöde via reläet, Noise-ramning, validerade enhetsnamn, blobbinnehåll (granskning 2026-12-01)
- [ ] Relä i Docker: registrering, närvaro, operatörsinloggning (nyckel + TOTP), vidarebefordran ([#6](https://github.com/Synt3x/voiddesk/issues/6))
- [x] CI: `cargo fmt --check`, `clippy`, `test`, MSRV, `cargo deny`, secret scanning (gitleaks) och fuzzning på varje push. Första körningen kontrolleras i [#10](https://github.com/Synt3x/voiddesk/issues/10)
- [ ] Release-CI på taggar: `VoidDesk-Host-Setup.exe` (Tauri/NSIS), `client.exe`, `relay.exe`, publik relä-image på ghcr, utkast till release (manifest signeras lokalt)
- [ ] Ihopparning av ny host: kod i installern, kort i klienten, SPAKE2, kryssruta för Direct
- [ ] Host som tjänst + agent, autostart som går att stänga av (admin)
- [ ] Klient: adressbok, grupper, online/offline, senast online, senast aktiv
- [ ] Skärmbild, mus, tangentbord, end-to-end-kryptering
- [ ] Åtkomst per klient (Password + accept / Approve login / Direct / Blocked), godkännanderuta, banner med Disconnect, ram runt skärmen
- [ ] Nyckelhierarki (rot offline + operatörs-CA), kodjämförelse vid enroll/ny host, spärrlista med löpnummer
- [ ] A/B-uppdatering med automatisk återgång
- [ ] Reläadressen skrivs in i installern och i klienten (inte inbakad), med kontroll av reläets identitet innan något skickas ([#7](https://github.com/Synt3x/voiddesk/issues/7))
- [ ] Avinstallation av hosten: tar bort tjänst, agent, nycklar och `%ProgramData%\VoidDesk`, och meddelar reläet och klienten att hosten är borta
- [ ] Testplan för varje release: Windows 10 och 11, låsskärm, UAC, omstart och återanslutning, uppdatering och återgång, UDP blockerat
- [ ] Integritet: samtycke vid installation (delning av aktivitet), "Clear history" på hosten
- [ ] Engångslösenord, klienter via ID, "Ask to be added"
- [ ] Signerade host-uppdateringar via GitHub Releases (reläet meddelar bara). Manifestets format: [#8](https://github.com/Synt3x/voiddesk/issues/8)
- [ ] Kvalitet: Optimize for Speed / Balanced / Quality, frame rate 15 / 30 / 60 / Auto, statuspill med hastighetsgraf

Valda tillägg:
- [ ] Urklipp och filöverföring (meddelanden: [#9](https://github.com/Synt3x/voiddesk/issues/9))
- [ ] Flera skärmar
- [ ] Omstart + automatisk återanslutning (även till inloggningsskärmen)
- [ ] Sessionslogg (ingen chatt)
- [ ] Favoriter, "Remove from list" med Undo, sessionsinställningar per dator
- [ ] Systemljud som inställning (på som standard, kan kryssas ur per förfrågan)
- [ ] Systeminfo i listan (Windows-version, disk, uptime, väntande uppdateringar)
- [ ] Endast titta (view-only)
- [ ] Fjärrterminal (PowerShell utan skärmbild), av tills admin slår på den (meddelanden: [#9](https://github.com/Synt3x/voiddesk/issues/9))

## Senare

- Direktanslutning (P2P via hole punching) för lägre latens, reläet som reserv ([#5](https://github.com/Synt3x/voiddesk/issues/5))
- "Notify me when it comes online" i klienten
- Wake-on-LAN via en annan host i samma nätverk
- Kör kommando/skript på flera hostar samtidigt
- Svenska som andra språk
- Uppdatering av `client.exe` ([#1](https://github.com/Synt3x/voiddesk/issues/1))

## Öppna frågor

Varje öppen fråga har ett GitHub-ärende. Där förs diskussionen, och beslutet skrivs sedan in i decisions.md.

- **Målgrupp** ([#11](https://github.com/Synt3x/voiddesk/issues/11)): bara familj och vänner, eller kunder? Måste avgöras innan reläets arkitektur låses.

- **Transport** ([#12](https://github.com/Synt3x/voiddesk/issues/12)): QUIC med WebSocket-reserv (rekommenderat för realtid) eller bara WebSocket i första versionen. Måste avgöras före reläet.
- **Kodsignering** (Authenticode, [#4](https://github.com/Synt3x/voiddesk/issues/4)): rekommenderas längre fram så att SmartScreen slutar varna. Installern kommer från GitHub (beslutat).
- **Server** för reläet: vilken maskin och IP? (port 51981 bestämd)
- **Release-manifest** ([#8](https://github.com/Synt3x/voiddesk/issues/8)) och **meddelanden för filer och terminal** ([#9](https://github.com/Synt3x/voiddesk/issues/9)): format inte bestämt.
- **Reläets identitet vid första kontakt** ([#7](https://github.com/Synt3x/voiddesk/issues/7)): adressen skrivs in (beslutat), men fingeravtrycket sätts fortfarande in vid bygget. Det får inte bli "lita på första kontakten". Förslag, inte beslutat: bara rotnyckelns publika del är inbakad, och reläet visar upp sin rotsignerade `RelayConfig` i `ServerHello`. Se "Förslag: RelayConfig vid första kontakt" i protocol.md.
- **Spärrlistans giltighetstid (7 dagar)** ([#2](https://github.com/Synt3x/voiddesk/issues/2)): klienten signerar bara om listan medan den är öppen. En vecka utan att öppna klienten (semester) gör alla Direct-hostar till Approve login, och i ett tomt hus kan ingen godkänna. Förslag: 30 dagar, men då kan en spärrad nyckel användas längre om ett övertaget relä håller inne listan. Inte beslutat.
- **Förlorad telefon (TOTP)** ([#3](https://github.com/Synt3x/voiddesk/issues/3)): hur Robin loggar in igen är inte bestämt.
- **Förlorad operatörs-CA** ([#13](https://github.com/Synt3x/voiddesk/issues/13), ligger på samma dator som klienten): behöver en offline-backup, eller en ersättare signerad av rotnyckeln. Annars kan nya klienter, hostar och spärrlistor inte signeras. Inte bestämt. En rotsignerad ersättare kräver något nytt i protokollet (se protocol.md).

## Risker

| Risk | Konsekvens | Åtgärd |
|---|---|---|
| Osignerad installer | Användaren får varningar, Defender kan blockera | Kodsigneringscertifikat, eller tydlig installationsguide |
| Rotnyckeln tappas bort | Inga host-uppdateringar, ingen ny `RelayConfig`, ingen ny operatörs-CA | Offline-backup (se operations.md) |
| Operatörs-CA:n tappas bort (t.ex. datorn går sönder) | Inga nya klienter, hostar eller spärrlistor, och Direct blir Approve login när listan går ut | Offline-backup eller rotsignerad ersättare (öppen fråga) |
| UDP blockerat hos användaren | Sämre realtid | WebSocket-reserv |
| Windows-uppdatering ändrar säkra skrivbordet | Låsskärm/UAC slutar fungera | Testa på Windows 10 och 11 inför varje release |
