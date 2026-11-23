# Roadmap

## MVP (version 1)

Grund:
- [ ] Relä i Docker: registrering, närvaro, operatörsinloggning (nyckel + TOTP), vidarebefordran
- [ ] Host som tjänst + agent, autostart som går att stänga av (admin)
- [ ] Klient: adressbok, grupper, online/offline, senast online, senast aktiv
- [ ] Skärmbild, mus, tangentbord, end-to-end-kryptering
- [ ] Tre åtkomstlägen, godkännanderuta, banner med Disconnect, ram runt skärmen
- [ ] Engångslösenord + valfritt fast lösenord
- [ ] Signerade host-uppdateringar och nedladdningssida
- [ ] Kvalitetslägen (Auto / Speed / Balanced / Quality, 30/60 fps)

Valda tillägg:
- [ ] Urklipp och filöverföring
- [ ] Flera skärmar
- [ ] Omstart + automatisk återanslutning (även till inloggningsskärmen)
- [ ] Chatt och sessionslogg på hosten
- [ ] Systeminfo i listan (Windows-version, disk, uptime, väntande uppdateringar)
- [ ] Endast titta (view-only)
- [ ] Fjärrterminal (PowerShell utan skärmbild, t.ex. för Windows Update i bakgrunden)

## Senare

- Direktanslutning (P2P via hole punching) för lägre latens, reläet som reserv
- "Notify me when it comes online" i klienten
- Wake-on-LAN via en annan host i samma nätverk
- Kör kommando/skript på flera hostar samtidigt
- Svenska som andra språk

## Öppna frågor

- **GUI-ramverk** för klient och host-UI: egui (snabbt att bygga, ritar video direkt i GPU), Slint (snyggare inbyggda kontroller) eller Tauri (webbteknik, enklast att matcha Blackout-designen exakt).
- **Transport**: QUIC med WebSocket-reserv (rekommenderat för realtid) eller bara WebSocket i första versionen.
- **Kodsignering** av host-installern (Authenticode). Utan det varnar SmartScreen och Defender kan flagga programmet.
- **Server** för reläet: vilken maskin och IP? (port 51981 bestämd)
- **Installation**: MSI eller egen exe-installer? Ska relä-adressen och rotnyckelns publika del bakas in vid bygget?

## Risker

| Risk | Konsekvens | Åtgärd |
|---|---|---|
| Osignerad installer | Användaren får varningar, Defender kan blockera | Kodsigneringscertifikat, eller tydlig installationsguide |
| Rotnyckeln tappas bort | Inga nya klienter eller uppdateringar | Offline-backup (se operations.md) |
| UDP blockerat hos användaren | Sämre realtid | WebSocket-reserv |
| Windows-uppdatering ändrar säkra skrivbordet | Låsskärm/UAC slutar fungera | Testa på Windows 10 och 11 inför varje release |
