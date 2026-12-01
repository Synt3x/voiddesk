# Beslutslogg

Nyast först. En post per beslut.

## 2026-12-01 – Repot pushat, öppna frågor som GitHub-ärenden
- **Område:** Drift / dokumentation
- **Källa:** Robin bad om commit och push.
- **Beslut:**
  1. `main` pushas till `github.com/Synt3x/voiddesk` (publikt). CI körs från och med nu på varje push.
  2. Varje öppen fråga i roadmap har ett GitHub-ärende. Diskussionen förs där, och beslutet skrivs in här. Nya: relä [#6](https://github.com/Synt3x/voiddesk/issues/6), relä-identitet vid första kontakt [#7](https://github.com/Synt3x/voiddesk/issues/7), release-manifest [#8](https://github.com/Synt3x/voiddesk/issues/8), filer/terminal [#9](https://github.com/Synt3x/voiddesk/issues/9), första CI-körningen [#10](https://github.com/Synt3x/voiddesk/issues/10), målgrupp familj eller kunder [#11](https://github.com/Synt3x/voiddesk/issues/11), transport [#12](https://github.com/Synt3x/voiddesk/issues/12), förlorad operatörs-CA [#13](https://github.com/Synt3x/voiddesk/issues/13).
  3. Status i README: tidig utveckling, inte redo att användas. "Produktions- och kundredo" kräver relä, host, klient och UI, och för kunder dessutom signering, extern granskning och villkor ([#11](https://github.com/Synt3x/voiddesk/issues/11)).
- **Ersätter:** "Remote läggs till och pushas först när Robin sagt ja" i roadmap.
- **Nivå:** TEST

## 2026-12-01 – Protokollgranskning: sessionstrafik, Noise-ramning och härdning av proto
- **Område:** Protokoll / säkerhet / CI
- **Källa:** Granskning av `crates/proto` ("är detta produktionsredo?"). Robin bad att det skulle fixas.
- **Beslut:**
  1. Sessionstrafik går över kontrollanslutningen: `SessionAccept`/`SessionDecline` från hosten, `SessionReady`/`SessionDeclined` till klienten, och `SessionData`/`SessionEnd`/`SessionEnded` åt båda håll. Varje `SessionData` är exakt ett Noise-meddelande (högst 65 535 byte). Klienten startar Noise. Se protocol.md, "Sessionsflöde".
  2. Noise används som byteström: `SessionMsg` ramas med `frame::encode` och strömmen delas i bitar om högst 65 519 byte. `VideoFrame`-delning finns kvar bara för bilder över 4 MB, med högst 16 delar.
  3. `requires_admin` är en uttömmande `match`, så ett nytt meddelande inte blir tillåtet för Helpers av misstag.
  4. Variantordning i enums är fryst: nya varianter bara sist. Test för de meddelanden gamla hostar behöver.
  5. `DeviceName` (validerat), `IpAddr` och `PublicKey` som egna typer i stället för `String`/`[u8; 32]`.
  6. Reläet avrundar `LastActive` igen (`normalized()`), och litar inte på hosten.
  7. `challenge_bytes` täcker relä-identiteten. `Revocations` och `RelayConfig` har nu definierat innehåll (`blobs.rs`).
  8. CI (fmt, clippy, test, cargo-deny, gitleaks, fuzz), fuzzmål i `fuzz/` och basimagerna i Dockerfilen låsta till digest.
- **Öppet:** release-manifestets format, meddelanden för `files` och `terminal`, och om `RelayConfig` ska ligga i `ServerHello` (förslaget i protocol.md).
- **Nivå:** TEST

## 2026-11-23 – Svar på "vad saknas": reläadress, nycklar, avinstallation, testplan
- **Område:** Säkerhet / drift / installation
- **Källa:** Robins svar, vidarebefordrade av designsessionen.
- **Beslut:**
  1. Namnet "Robin" får stå i den publika dokumentationen.
  2. Reläets adress **skrivs in** i både host och klient. Den bakas inte in. Installern är NSIS (redan beslutat).
  3. Robin accepterar att klientens adressbok försvinner om datorn går förlorad. Ingen återställning byggs för den.
  4. Uppdatering av `client.exe` görs senare, som ett GitHub-ärende.
  5. Avinstallation av hosten och en testplan för varje release läggs till i roadmap.
- **Öppet, inte beslutat:** spärrlistans 7 dagar (förslag 30), förlorad telefon/TOTP, förlorad operatörs-CA, och hur reläets identitet kontrolleras vid första kontakten (förslag: rotsignerad `RelayConfig` i `ServerHello`, se protocol.md).
- **Följd:** en inskriven adress får inte leda till "lita på första kontakten". Tills frågan är avgjord sätts relä-fingeravtrycket in vid bygget som förut.
- **Ersätter:** "Reläets IP/värdnamn … sätts in vid bygget" i "Ett publikt repo".
- **Nivå:** TEST

## 2026-11-23 – README på engelska med skärmdumpar
- **Område:** Dokumentation
- **Beslut:** README börjar på engelska (repot är publikt) med en kort beskrivning, "Vibe-coded with Claude", status och skärmdumpar från mockupen (`docs/screenshots/`, renderade i 2x). Därefter kommer funktionslistan, kom igång och licensen. Den svenska dokumentationslistan ligger längre ner. Skärmdumparna innehåller bara påhittade exempeldata.
- **Också:** buggfix i mockupen. Den aktiva flikens text syntes inte efter det mörka temat, och är nu vit.
- **Nivå:** TEST

## 2026-11-23 – mockup2 heter nu mockup/
- **Område:** Dokumentation
- **Beslut:** Den första platta designen (gamla `mockup/`) är borttagen, och `mockup2/` har bytt namn till `mockup/`. Länkar i README och docs pekar på `mockup/`. Äldre poster i loggen nämner fortfarande mockup2, och de syftar på det som nu är `mockup/`. Live-canvasen är oförändrad: https://claude.ai/artifact/E8ngTgoh824rFv6qdgRiVH
- **Nivå:** TEST

## 2026-11-23 – Licens GPL-3.0 och repo-namn
- **Område:** Juridik / drift
- **Beslut:**
  - Licensen är GPL-3.0 (`LICENSE`, `license = "GPL-3.0-only"` i workspace). Claude valde "only" i stället för "or-later": det ger inga automatiska rättigheter under framtida GPL-versioner. Robin kan byta till "or-later" om han vill.
  - Repot heter `voiddesk` och ligger på Robins personliga GitHub-konto: `github.com/<login>/voiddesk` och `ghcr.io/<login>/voiddesk-relay`. Det är publikt (se "Ett publikt repo").
  - Repot skapas och pushas inte förrän Robin uttryckligen sagt ja.
- **Repo:** `https://github.com/Synt3x/voiddesk`, relä-image `ghcr.io/synt3x/voiddesk-relay` (ghcr kräver gemener). Remote och push först efter Robins ja.
- **Nivå:** TEST

## 2026-11-23 – "Vibe-coded" står i README
- **Område:** Dokumentation / öppenhet
- **Beslut:** README har högst upp ett synligt avsnitt på engelska: koden är till stor del skriven av AI (Claude) under Robins ledning och granskning. Det är ett privat projekt för familj och vänner och inte granskad programvara, så man använder det på egen risk. Avsnittet hänvisar till security.md och SECURITY.md (privat rapportering av säkerhetsproblem).
- **Öppet:** vilken licens (LICENSE).
- **Nivå:** TEST

## 2026-11-23 – Ett publikt repo (ersätter "privat kod + publikt release-repo")
- **Område:** Drift / säkerhet
- **Beslut:**
  - Koden och GitHub Releases (`VoidDesk-Host-Setup.exe`, `client.exe`, `relay.exe`, `manifest.json`) ligger i samma **publika** repo. Hostar uppdaterar sig därifrån utan token, och rotsignatur + sha256 kontrolleras som förut.
  - Relä-imagen är publik på ghcr, så servern hämtar den utan `docker login`.
  - Hålls utanför repot: rotnyckeln och admin-filer, `.env` och secrets. Reläets IP/värdnamn och fingeravtryck sätts in vid bygget från Actions-variabler och -secrets. CI kör secret scanning.
  - Rekommendation (Robins val): stäng av eller begränsa issues och PR från utomstående.
- **Ersätter:** det privata repot med ett separat publikt release-repo, och PAT-inloggningen mot ghcr.
- **Nivå:** TEST

## 2026-11-23 – Installation och ihopparning av nya hostar
- **Område:** Host / klient / säkerhet
- **Beslut:**
  1. Installern är en fil, `VoidDesk-Host-Setup.exe`, byggd med Tauri/NSIS i CI. Ingen MSI. Den är osignerad tills vidare. Tyst installation är bra att ha.
  2. Installern avslutas med Host ID, en kod på 6 siffror och kryssrutan "Let Robin connect without asking" (av som standard).
  3. Nya hostar godkänns från **klienten**. Kortet "New computer … wants to join" i My computers syns bara för Admin. Robin skriver in koden och klickar Accept. Det godkänner hosten på reläet, och hosten lägger till klienten som **Direct** om kryssrutan var ikryssad, annars som **Approve login**.
  4. Reject tar bort den väntande hosten, med Undo i 10 s. Relay log visar fortfarande händelsen men behövs inte.
  5. Mockup2 ändras inte. Kortet och installerns skärmar beskrivs i architecture.md.
- **Invändning (Claude, inbyggd i beslutet):** koden **skrivs in** i stället för att bara jämföras. En kod som räknas fram ur en nyckel och jämförs med ögonen kan ett övertaget relä förfalska på några sekunder genom att prova nyckel efter nyckel. Därför är koden ett engångslösenord i en SPAKE2-kontroll direkt med hosten: en gissning per försök och ny kod efter 3 fel. Samma gäller när nya klienter godkänns. För Robin blir det samma antal klick, han skriver bara in koden han får per telefon.
- **Ersätter:** "kodjämförelse" i tidigare poster och godkännandet av hostar i Relay log.
- **Nivå:** TEST

## 2026-11-23 – Product check: proto
- **Område:** Protokoll / säkerhet
- **Beslut:**
  1. **Blockerande, åtgärdat.** Reläet skickar alltid senaste host-versionen, i `ServerHello { proto_version, latest_host_version, challenge }` och i `RelayToHost::Refused { code, latest_host_version }`. En nekad eller för gammal host uppdaterar sig då från GitHub i stället för att fastna. De två första fälten i `ServerHello` är frysta för alltid, och ett test vaktar det.
  2. **Blockerande, åtgärdat.** `ClientCert` har `role: Admin | Helper`, som ingår i signaturen. Reläet nekar adminmeddelanden från Helper (`Forbidden`, via `ClientToRelay::requires_admin`). Klientens UI döljer Relay log-åtgärder för Helper.
  3. "Senast aktiv" är avrundad tid i stället för grova intervall: `LastActive { Now, MinutesAgo, Hidden }`. Hosten avrundar (1, 2, 5, 10, 15, 30 min, sedan hela timmar, sedan hela dagar) så exakta tider aldrig lämnar datorn. Klienten visar "Active 2 min ago", "3 h ago" eller "yesterday".
  4. Exakt vad varje signatur täcker är definierat i `sign.rs`, med ett eget prefix per typ (klientcert, hostgodkännande, utmaning, spärrlista, relay-config, release-manifest).
  5. `VideoFrame` har `frag`/`frags` för bilder större än 4 MB.
  6. `FrameDecoder` dokumenterar att anroparen läser i bitar som inte är större än gränsen.
  7. `Signature` är alltid `[u8; 64]`.
  8. `Fingerprint::short()` är bara för visning. Verifiering sker alltid med fullt fingeravtryck eller kodjämförelse.
  9. CI ska köra `cargo fmt --check` (rustfmt finns inte på Robins dator).
- **Varför:** Product check av `crates/proto` med Robin.
- **Ersätter:** de grova aktivitetsintervallen i "Senast online och senast aktiv".
- **Nivå:** TEST

## 2026-11-23 – Bygget: ett repo, Tauri, release-artefakter
- **Område:** Arkitektur / drift
- **Beslut:**
  1. Ett GitHub-repo med ett Cargo-workspace enligt [structure.md](structure.md) (proto, relay, host, client, admin). Inga separata repon och ingen kombinerad host- och klient-exe.
  2. GitHub Actions bygger på taggade releaser:
     - `host.exe` med installer
     - `client.exe`
     - reläet som Docker-image på `ghcr.io/<owner>/voiddesk-relay` (versionstagg + `latest`)
     - `relay.exe` (samma crate byggd för Windows)
  3. `relay.exe` är bara för test och LAN, eftersom härdningen bara gäller i containern. Därför får relay-craten inte ha Linux-specifika beroenden.
  4. `voiddesk-admin` byggs bara lokalt och kommer aldrig med i publika releaser.
  5. GUI: Tauri för både host och klient, med HTML/CSS enligt mockup2. Video visas via canvas + WebCodecs.
  6. Byggordning: proto → relay (+ Dockerfile, CI för image och relay.exe) → host core → klient core → Tauri-UI. Efter varje del görs en product check.
- **Varför:** Robins beslut, förmedlat av designsessionen. Tauri gör det enkelt att matcha mockupen exakt.
- **Ersätter:** öppna frågan om GUI-ramverk (egui rekommenderades tidigare).
- **Öppet:** repo-namn, ägare för ghcr och publikt/privat. Det behövs när CI sätts upp.
- **Nivå:** TEST

## 2026-11-23 – Delning på som standard (systemljud och senast aktiv)
- **Område:** Host / integritet
- **Beslut:** Under Settings › Sharing på hosten är både "Share system audio" och "Show when I was last active" **på** som standard. Kryssrutan "Hear system audio" i förfrågan är därför ikryssad som standard, men användaren kan kryssa ur den vid varje förfrågan.
- **Varför:** Robins val. Han hjälper familjen och vill höra ljud och se aktivitet utan extra steg.
- **Invändning:** Claude föreslog att båda skulle vara av som standard av integritetsskäl. Systemljud kan avslöja samtal, musik eller videomöten, och "senast aktiv" visar när någon sitter vid datorn. Robin valde på som standard. Det mildras av att användaren ser valet i varje förfrågan och kan stänga av båda under Settings › Sharing, och av att bannern visar när någon är ansluten.
- **Ersätter:** standardvärdet i punkt 10 i "Product check: ny design".
- **Nivå:** TEST

## 2026-11-23 – Mörkt tema överallt + ljud-popover i sessionen
- **Område:** GUI
- **Beslut:**
  - Host och klient får samma mörka utseende som sessionen. Bakgrund `#16133A`, kort `#221E4A`, kanter `#38336B`, avdelare och knappar `#2C2858`, text `#FFFFFF`, dämpad text `#B7B3D6`. Accent och aktiv flik är gul `#FFC21A`, primärknappen är fortfarande `#3B4CFF` med vit text. Taggar har mörka toner (se [mockup2/README.md](../mockup2/README.md)). Hostens ID visas i gult, och Undo-toasten är inverterad.
  - Ljudknappen i sessionen öppnar popovern "Remote audio" med mute/unmute och en volymreglage 0–100 % (steg 5, standard 70 %). Ikonen blir en överstruken högtalare när ljudet är av, och att dra i reglaget slår på ljudet. Inställningen påverkar bara uppspelningen i klienten, inte hostens volym, och sparas per dator. Bara en utfälld meny (ljud eller anslutning) är öppen åt gången.
- **Ersätter:** punkt 3 i "Product check: ny design" (ljus klient och host) och de ljusa färgerna i "Ny design: platt och färgstark". Layout och typsnitt är oförändrade.
- **Nivå:** TEST

## 2026-11-23 – Product check: ny design
- **Område:** GUI / host / säkerhet
- **Beslut** (Robins svar, förmedlade från designsessionen):
  1. Den platta designen ersätter Glow överallt.
  2. Hostens Home: nyckellistan går att fälla ihop ("Unattended access: 2 keys ›"). Det valdes framför att flytta den till Settings eller göra fönstret större.
  3. Sessionsfönstret är mörkt, klient och host är ljusa. *(Ersatt: allt är mörkt, se "Mörkt tema överallt".)*
  4. Chatten tas bort helt, på både klient och host.
  5. "Ask before control" tas bort. Åtkomsten bestäms bara per klient.
  6. Att lägga till eller ta bort en nyckel kräver admin på hosten och kan inte göras under en session.
  7. Nycklar läggs till med klient-ID + kodjämförelse, inte genom att klistra in ett fingeravtryck.
  8. Läget väljs per nyckel: Direct / Approve login / Blocked.
  9. Att ta bort en nyckel gäller direkt och avslutar en pågående session från den klienten. Undo visas i 10 s, ingen bekräftelse.
  10. Systemljud blir en inställning på hosten plus en kryssruta i förfrågan. *(Standardvärdet ändrat till på, se "Delning på som standard".)*
  11. En inkommande förfrågan nekas automatiskt efter 30 s.
  12. End session avslutar utan bekräftelse.
  13. Frame rate 15 / 30 / 60 / Auto, Auto som standard.
  14. Optimize for: Auto / Speed / Balanced / Quality, Auto som standard.
  15. Sessionsinställningar (fps, optimize, monitor) sparas per dator, lokalt i klienten.
  16. Codec visas bara i den utfällda statuspanelen.
  17. Datorlistan: en grå rad under namnet med "Active 2 min ago · anteckning". Anteckningen redigeras via ⋯-menyn på raden.
  18. Relay log är en egen flik (Computers / Relay log / Settings), med badge när något väntar på Accept.
  19. Files-fliken tas bort. Filer skickas bara via Send files i sessionen.
  20. Offline-datorer är nedtonade med "Last online …". Nytt: favoriter fästa överst, och "Remove from list" i ⋯-menyn (med Undo). Ingen Wake-on-LAN och ingen "notify when online".
- **Varför:** Product check av den nya designen med Robin.
- **Ersätter:** hostens Settings › Clients som enda plats för klienter (nu på Home, hopfällbart), kvalitetslägena 30/60 fps, och chatten i sessionen.
- **Mockup:** alla punkter visas i [mockup2/](../mockup2/README.md) (live: https://claude.ai/artifact/E8ngTgoh824rFv6qdgRiVH). Den visar också två små tillägg: "Rename" i ⋯-menyn och en ljudknapp i sessionen. Namnet i gränssnittet är "voiddesk". `mockup/` sparas som historik.
- **Nivå:** TEST

## 2026-11-23 – Ny design: platt och färgstark (ersätter "Glow överallt")
- **Område:** GUI / funktioner
- **Beslut:** Designen i [mockup/](../mockup/README.md) (live: https://claude.ai/artifact/PfRQouhgVvcopCeQ4baJgi) är referensen.
  - **Utseende:** ljus bakgrund `#F4F3EF`, vita kort med tunn kant `#E3E1DA`, text `#16133A`, primär `#3B4CFF`, gul `#FFC21A` för huvudhandlingen, och rosa, orange, lila och grönt som tonade taggar och ikonrutor. Sessionsfönstret är mörkt (`#16133A`). Typsnitt: Bricolage Grotesque för rubriker, Inter för brödtext och JetBrains Mono för ID:n, nycklar och siffror. "beam" i mockupen är bara en platshållare, produkten heter VoidDesk.
  - **Host, hem:** ID på en rad med kopiera, engångslösenord med kopiera och förnya, samt "Ask before control". "Unattended access" visar listan över tillåtna klientnycklar (enhetsnamn + SHA256-fingeravtryck, ta bort) och "Add key". Det motsvarar Trusted + Direct per klient och kräver fortfarande admin. Inställningen är låst under en session.
  - **Host, inkommande förfrågan:** "See my screen" är alltid ikryssad och märkt Required. Valbara: styra mus och tangentbord, skicka och ta emot filer, höra systemljud. Decline/Accept med nedräkning. Ingen förvald knapp och 1 s fördröjning (som tidigare).
  - **Klient:** en kolumn med New connection (partner-ID + Connect), My computers (kompakt lista med online-prick) och My access key (fingeravtryck + kopiera). Toppflikar: Computers / Files / Settings, plus My ID.
  - **Session:** ingen chatt. En statuspill (Mbit/s | ms | fps | läge) fälls ut till en hastighetsgraf, Frame rate 15 / 30 / 60 / Auto och Optimize for Speed / Balanced / Quality. Ikonknappar med tooltip för filer, Ctrl+Alt+Del och helskärm. "Monitor 1" och "End session" har text.
- **Behålls från tidigare beslut och ska in i den nya designen:** anteckningar per dator (lokalt, krypterade), "senast aktiv", Relay log, Settings › Clients (Password + accept / Approve login / Direct / Blocked), "Ask to be added", host-bannern med Disconnect, "Terminal off", codec i sessionsstatistiken, möjligheten att stänga av delning av aktivitet.
- **Ersätter:** "Glow överallt", chatt i sessionen, och 30/60 fps (nu 15/30/60/Auto).
- **Säkerhetsregel som gäller oavsett "Ask before control":** en klient som hosten inte har lagt till kräver alltid ID + lösenord + godkännande. "Ask before control" påverkar bara betrodda klienter (Approve login eller Direct).
- **Nytt:** systemljud. Det kommer med i MVP om det inte försenar skärmbild och input, annars senare.
- **Nivå:** TEST

## 2026-11-23 – Anteckningar per dator, datorlistan som lista
- **Område:** Klient / integritet
- **Beslut:** Datorerna visas som en lista (namn, senast aktiv, ID, åtkomst), utan runda ikoner. Offline-datorer visas nedtonade. Varje dator kan ha en anteckning, som redigeras i fältet under knapparna och visas i listan efter "senast aktiv". Anteckningar sparas **bara lokalt i klienten**, krypterade med klientnyckelns lösenord, och skickas aldrig till reläet.
- **Varför:** Robins önskan. Anteckningar om familjens datorer är privata och ska inte finnas på det publika reläet.
- **Notera:** Skriv aldrig lösenord i anteckningar. Fältets exempeltext visar vad som passar.
- **Nivå:** TEST

## 2026-11-23 – Glow överallt (ersatt av "Ny design: platt och färgstark")
- **Område:** GUI
- **Beslut:** Även klientens huvudfönster använder Glow. Hela produkten (klient, session och host) har samma utseende: violett glas, rundade kort, orange glödande primärknappar och turkos för online/OK. Blackout används inte längre i VoidDesk. Mockupens sida "VoidDesk (Glow)" är referensen.
- **Ersätter:** "Design: Blackout på klienten, Glow på hosten".
- **Nivå:** TEST

## 2026-11-23 – Hosten utan historikflik, sessionsskärmen i Glow
- **Område:** GUI
- **Beslut:** Hostens fönster är mindre (cirka 400×500) och har bara flikarna Home och Settings. Historiklistan är borttagen från hosten och fältikonens meny (Home visar bara senaste session). Förfrågningar hanteras i en egen ruta. Klientens sessionsfönster (fjärrskärmen) använder Glow-färgerna, medan klientens huvudfönster ligger kvar i Blackout.
- **Varför:** Robins önskan om ett enklare och mindre host-fönster, och samma utseende på skärmen som hosten.
- **Ersätter:** "Hostens historik: en rad per händelse".
- **Nivå:** TEST

## 2026-11-23 – Design: Blackout på klienten, Glow på hosten (ersatt av "Glow överallt")
- **Område:** GUI
- **Beslut:** Robins operatörsklient använder Blackout (svart, kompakt, en orange accent). Allt familjen ser på hosten (huvudfönster, godkännanderuta, förfrågan, banner, fältikon) använder Glow: violett glas, rundade kort, orange glödande ikoner och turkos för status. Mockupens sida "VoidDesk (Mix)" är referensen.
- **Varför:** Robin valde mix. Glow känns vänligare för icke-tekniska användare, och Blackout är effektivt för operatören.
- **Nivå:** TEST

## 2026-11-23 – Installer och uppdateringar via GitHub Releases (ersätter nedladdning från reläet)
- **Område:** Releaser / säkerhet
- **Beslut:** Reläet delar aldrig ut filer, det meddelar bara att en ny version finns. Hosten hämtar fil och rotsignerat manifest från en inbyggd GitHub Releases-adress. Nya användare får länken till GitHub av Robin.
- **Varför:** Löser den blockerande punkten från product check: ett övertaget relä kan inte dela ut en falsk installer.
- **Invändning:** Claude rekommenderade Authenticode-signering. Robin valde GitHub utan kodsignering tills vidare, så SmartScreen visar "Unknown publisher" vid första installationen.
- **Nivå:** TEST

## 2026-11-23 – Product check: åtgärder efter oberoende granskning
- **Område:** Säkerhet / drift
- **Beslut:** Följande infördes i security.md, architecture.md, protocol.md och operations.md:
  - Rotnyckeln är strikt offline och signerar bara releaser, operatörs-CA:n och `RelayConfig`. En operatörs-CA på Robins dator signerar klienter, hostar och spärrlistor.
  - Kodjämförelse när en ny klient eller host godkänns, så att reläet inte kan skjuta in falska.
  - Spärrlistan har löpnummer och är giltig i 7 dagar. Är den för gammal blir Direct automatiskt Approve.
  - Det är relä-identiteten som pinnas, och den kan bytas via en rotsignerad `RelayConfig`. `data_key` säkerhetskopieras separat.
  - A/B-uppdatering med automatisk återgång, och aldrig uppdatering under en session.
  - Uppdelad lokal kanal (användare/admin), och agenten visar att den är äkta när den skickar Allow.
  - Godkännanderutor har ingen förvald knapp och en fördröjning på 1 s.
  - Systeminfo skickas bara end-to-end. Övervakning visas i klienten, och `/healthz` ersattes av ett CLI-kommando.
- **Varför:** Den oberoende granskningen visade att ett övertaget relä, eller Robins egen dator, annars kunde ge åtkomst till alla hostar eller göra dem oåtkomliga.
- **Kvar som blockerande:** hur den första installern delas ut. Löst med GitHub Releases (se posten ovan).
- **Nivå:** TEST

## 2026-11-23 – Alternativ design "Glow" i mockupen
- **Område:** GUI
- **Beslut:** En andra sida i mockupen med mjukt violett glas, rundade kort, orange glödande ikoner och turkos status. Blackout ligger kvar tills Robin väljer.
- **Nivå:** TEST

## 2026-11-23 – Reläet härdas
- **Område:** Säkerhet / drift
- **Beslut:** Hotmodell och åtgärder i [security.md](security.md). I korthet: en port, inget webbadmin, gränser och automatisk IP-spärr vid brute force, nya hostar måste godkännas i Relay log, spärrlista signerad av rotnyckeln, container som icke-root med skrivskyddat filsystem och `cap_drop: ALL`, krypterade hemligheter via Docker secret.
- **Varför:** Robin bad om ett säkert relä. Målet är att ett helt övertaget relä ändå inte ger åtkomst till någon dator.
- **Nivå:** TEST

## 2026-11-23 – Klienter läggs till med ID, förfrågningar utan session
- **Område:** Host / säkerhet
- **Beslut:** Varje operatörsklient har ett eget ID (visas i klientens Settings). I hostens Settings › Clients kan admin lägga till en klient med dess ID och välja Password + accept / Approve login / Direct / Blocked. En klient kan också skicka "Ask to be added" till en host, men **bara när ingen session pågår**. Användaren får då rutan Add / Not now / Block. Max en förfrågan per klient och timme, och funktionen kan stängas av.
- **Varför:** Robin vill kunna bli tillagd utan att först fjärrstyra, och utan att kunna godkänna sig själv under en session.
- **Nivå:** TEST

## 2026-11-23 – Fjärrterminal måste slås på av användaren
- **Område:** Host / säkerhet
- **Beslut:** PowerShell-åtkomst är av som standard. Bara admin på hosten kan slå på den, och inte medan någon är ansluten. Alla åtkomstinställningar är låsta under en session. I klienten visas "Terminal off" när den inte är påslagen.
- **Varför:** Robins krav: den som fjärrstyr ska inte kunna ge sig själv mer åtkomst.
- **Nivå:** TEST

## 2026-11-23 – Fast lösenord tas bort
- **Område:** Host
- **Beslut:** Bara engångslösenord. Den som hjälper regelbundet blir betrodd klient i stället (Approve login eller Direct).
- **Varför:** Robins beslut. Ett fast lösenord blir lätt en svag punkt som delas och aldrig byts.
- **Nivå:** TEST

## 2026-11-23 – Hostens historik: en rad per händelse (ersatt, historiken borttagen från hosten)
- **Område:** GUI
- **Beslut:** History visar tid, statusfärg, klient och händelse på en rad. Block/Add finns bara på rader där det är relevant (förfrågningar, felaktiga lösenord). Inställningar per klient ligger under Settings › Clients.
- **Nivå:** TEST

## 2026-11-23 – Kompakta fönster
- **Område:** GUI
- **Beslut:** Klientens huvudfönster är litet (cirka 760×600) med flikarna Computers, Relay log och Settings. Vald dator fälls ut i listan i stället för en sidopanel. Sessionsfönstret får vara stort. Hostens fönster (cirka 520×600) har flikarna Home, History och Settings, och inställningarna är grupperade. Chatten i sessionen slås av och på med en knapp.
- **Varför:** Robins återkoppling på första mockupen: fönstren var för stora.
- **Nivå:** TEST

## 2026-11-23 – Reläets historik: Accept / Block
- **Område:** Relä / säkerhet
- **Beslut:** Reläet loggar händelser (ny klient vill ha åtkomst, misslyckade inloggningar, sessioner, online/offline, uppdateringar). Loggen visas i klientens flik Relay log. **Accept** på en ny klient signerar den med rotnyckeln lokalt på Robins dator. **Block** spärrar en klientnyckel eller IP-adress på reläet.
- **Varför:** Robin vill kunna godkänna eller spärra direkt från historiken.
- **Nivå:** TEST

## 2026-11-23 – Relä nås via IP/värdnamn och port 51981
- **Område:** Drift / säkerhet
- **Beslut:** Klient och host ställs in med reläets IP eller värdnamn och port, där 51981 är standard (TCP + UDP). Reläet sköter TLS själv med ett eget certifikat vars nyckel låses fast (pinnas) i klient och host vid installation. Caddy/Let's Encrypt behövs inte. Bara admin kan ändra reläadressen på en host.
- **Varför:** Robin vill ange IP direkt. Let's Encrypt kräver normalt ett domännamn, och en fastlåst nyckel är lika säker utan beroende av en certifikatutfärdare.
- **Nivå:** TEST

## 2026-11-23 – Åtkomst styrs per klient (ersätter "Tre åtkomstlägen")
- **Område:** Säkerhet / host
- **Beslut:**
  - En klient som hosten **inte** litar på kräver alltid **ID + lösenord + godkännande**. Det går inte att ändra.
  - I hostens flik History visas alla klienter som försökt ansluta. Där finns **Block** och **Trust**.
  - En betrodd klient ställs in på **Approve login** (användaren klickar Allow, inget lösenord) eller **Direct** (inget godkännande).
  - **Block** kan alla användare göra. **Trust**, **Unblock** och byte till Direct kräver administratör.
  - Banner med Disconnect visas alltid under en session.
- **Varför:** Robins förtydligande. Ingen ska kunna komma in utan lösenord innan hosten uttryckligen har litat på klienten.
- **Invändning:** Claude föreslog att bara åtgärder som *minskar* åtkomst (Block) ska gå utan admin, så att en annan användare på datorn inte kan ge sig själv direktåtkomst. Inkluderat i beslutet.
- **Nivå:** TEST

## 2026-11-23 – Kvalitetslägen för bildströmmen
- **Område:** Klient / host / prestanda
- **Beslut:** Lägena Auto (anpassar sig efter nätet), Speed, Balanced och Quality, plus val av 30/60 fps. Klienten visar latens, faktisk fps, bitrate och codec under bilden.
- **Varför:** Användaren vill ha det så nära realtid som möjligt, men också kunna välja skärpa (t.ex. läsa text) eller låg bandbredd.
- **Nivå:** TEST

## 2026-11-23 – Allt end-to-end-krypterat
- **Område:** Säkerhet
- **Beslut:** TLS till reläet, och inuti det en Noise-session direkt mellan klient och host. Reläet vidarebefordrar bara krypterade paket.
- **Varför:** Reläet är publikt. Ett intrång där ska inte ge åtkomst till skärmar eller tangenttryck.
- **Nivå:** TEST

## 2026-11-23 – Senast online och senast aktiv
- **Område:** Relä / klient / integritet
- **Beslut:** Reläet sparar när hosten senast var ansluten. Hosten skickar även en grov uppgift om när användaren senast rörde mus/tangentbord (t.ex. "2 min ago", "3 h ago") – aldrig vad den gjorde. Användaren kan stänga av delningen av aktivitet.
- **Varför:** Robin vill se om någon sitter vid datorn innan han ansluter.
- **Nivå:** TEST

## 2026-11-23 – Designen poleras som för kunder
- **Område:** GUI
- **Beslut:** Användarna är familj och vänner (testnivå), men design och texter ska hålla kund-/företagsnivå. Blackout användes först (ersatt av Glow).
- **Varför:** Robins önskan. Icke-tekniska användare ska känna förtroende för programmet.
- **Nivå:** TEST (med LIVE-krav på design)

## 2026-11-23 – Gränssnitt på engelska
- **Område:** Språk
- **Beslut:** All UI-text på engelska. Strängar samlas ändå på ett ställe så att svenska kan läggas till senare.
- **Nivå:** TEST

## 2026-11-23 – Huvudnyckeln ligger offline hos Robin
- **Område:** Säkerhet / releaser
- **Beslut:** En Ed25519-rotnyckel skapas och förvaras på Robins dator. Den signerar (1) klientcertifikat som får styra och (2) host-releaser. Reläet lagrar och kontrollerar signaturer men har aldrig den privata nyckeln. Verktyg: `voiddesk-admin`.
- **Varför:** Ett intrång på reläet ska inte kunna skapa nya klienter eller skicka ut skadliga uppdateringar till alla hostar.
- **Nivå:** TEST

## 2026-11-23 – Bara hosten distribueras och uppdateras via reläet (ersatt av GitHub Releases)
- **Område:** Releaser
- **Beslut:** Robin laddar upp signerade host-versioner till reläet. Hostarna kontrollerar signaturen och uppdaterar sig själva (ingen nedgradering). Reläet har en nedladdningssida för nya användare. Klienten distribueras inte via reläet.
- **Nivå:** TEST

## 2026-11-23 – Tre åtkomstlägen på hosten (ersatt, se "Åtkomst styrs per klient")
- **Område:** Säkerhet / host
- **Beslut:**
  1. **ID + lösenord + godkänn** – standard.
  2. **Godkänn** – användaren klickar Allow, inget lösenord.
  3. **Direkt** – inget godkännande, men bara för klienter som hosten själv har litat på tidigare (via läge 1). Reläets signatur krävs alltid men räcker aldrig ensam.
  I alla lägen visas en banner med "Disconnect" medan någon är ansluten. Bara administratör på datorn kan byta läge, och det går aldrig att byta från klienten.
- **Varför:** Robin hjälper vissa regelbundet och vill slippa godkänna varje gång, utan att ett intrång på reläet ger direkt åtkomst.
- **Invändning:** Claude föreslog att läge 3 inte får lita på enbart reläets signatur. Robin höll med.
- **Nivå:** TEST

## 2026-11-23 – Lösenord: engångs + valfritt fast (fast lösenord borttaget, se ovan)
- **Område:** Säkerhet / host
- **Beslut:** Ett nytt engångslösenord skapas efter varje session. Admin kan dessutom sätta ett fast lösenord. Lösenordet kontrolleras med en PAKE mellan klient och host, så reläet ser det aldrig.
- **Nivå:** TEST

## 2026-11-23 – Operatörsinloggning: nyckel + lösenord + TOTP
- **Område:** Säkerhet / relä
- **Beslut:** Klientens nyckel skapas lokalt, skyddas med lösenord och signeras av rotnyckeln. Inloggning mot reläet kräver även TOTP. "Remember me" gäller 30 dagar per dator.
- **Nivå:** TEST

## 2026-11-23 – Hosten körs som Windows-tjänst + agent
- **Område:** Host / Windows
- **Beslut:** En tjänst som SYSTEM startar en agent i den inloggade användarens session. Det gör att UAC-rutor, låsskärm och omstart med återanslutning fungerar. Autostart stängs av i inställningarna (kräver admin) och sätter tjänsten till manuell start.
- **Varför:** Ett vanligt autostart-program kan inte se eller klicka på UAC och inloggningsskärmen.
- **Nivå:** TEST

## 2026-11-23 – Klienten är ett eget program på Robins dator
- **Område:** Arkitektur
- **Beslut:** Operatörsklienten är ett skrivbordsprogram, inte en webbklient bredvid reläet.
- **Varför:** Bara reläet blir publikt och kan inte styra något på egen hand. Ett eget program kan fånga Win/Alt+Tab och avkoda video med hårdvaran.
- **Nivå:** TEST
