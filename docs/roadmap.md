# Roadmap

## MVP (version 1)

Grund:
- [x] `proto`: meddelanden, ramning, ID:n, signaturprefix, roller, fryst `ServerHello`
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

## Öppna frågor

- **Transport**: QUIC med WebSocket-reserv (rekommenderat för realtid) eller bara WebSocket i första versionen.
- **Licens**: vilken licens ska det publika repot ha? (Robins val.)
- **Kodsignering** (Authenticode): rekommenderas längre fram så att SmartScreen slutar varna. Installern kommer från GitHub (beslutat).
- **GitHub-repo**: namn, ägare (för `ghcr.io/<owner>/voiddesk-relay`) och om det ska vara publikt (releaser måste kunna laddas ner utan inloggning). Behövs när CI sätts upp.
- **Server** för reläet: vilken maskin och IP? (port 51981 bestämd)
- **Installation**: MSI eller egen exe-installer? Ska relä-adressen och rotnyckelns publika del bakas in vid bygget?

## Risker

| Risk | Konsekvens | Åtgärd |
|---|---|---|
| Osignerad installer | Användaren får varningar, Defender kan blockera | Kodsigneringscertifikat, eller tydlig installationsguide |
| Rotnyckeln tappas bort | Inga nya klienter eller uppdateringar | Offline-backup (se operations.md) |
| UDP blockerat hos användaren | Sämre realtid | WebSocket-reserv |
| Windows-uppdatering ändrar säkra skrivbordet | Låsskärm/UAC slutar fungera | Testa på Windows 10 och 11 inför varje release |
