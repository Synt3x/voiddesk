# Säkerhet

Reläet är den enda publika delen och därför det mest utsatta. Grundtanken är att **ett helt övertaget relä ändå inte ska ge åtkomst till någon dator**. Reläet ska också klara att utsättas för skanning, brute force och överbelastning.

## Vad en angripare kan och inte kan

| Angripare | Kan | Kan inte |
|---|---|---|
| Någon på internet | Hitta port 51981, försöka logga in | Se hostlistan, nå en host, gissa ID:n (allt kräver inloggad operatör) |
| Någon som stjäl Robins klientfil | Inget utan lösenordet till nyckelfilen + TOTP | — |
| Någon som stjäl klientfil + lösenord + TOTP | Ansluta som Robin. Till **Direct**-hostar utan hinder tills spärren når dem. | Komma förbi "Password + accept" utan användarens lösenord och OK. Behålla Direct efter spärr: hosten nedgraderar Direct till Approve om den inte fått en färsk spärrlista på 7 dagar. |
| Någon som tar över reläet helt | Se vem som pratar med vem och när, stoppa trafik | Läsa skärm/tangenttryck (E2E), skapa klienter eller uppdateringar (rotnyckeln är offline), ansluta direkt (hosten kräver egen betrodd klientnyckel) |
| En användare på host-datorn (inte admin) | Neka, koppla från, blockera | Lägga till klienter, slå på Direct eller terminal |
| Operatören under en session | Allt användaren kan göra med mus/tangentbord | Ändra hostens åtkomstinställningar via VoidDesk (låsta under session) |

> Ärligt förbehåll: om användarkontot på hosten är administratör och operatören godkänner en UAC-ruta under sessionen, kan operatören i praktiken göra allt en admin kan, även ändra filer. Låset under session skyddar mot misstag och enkla ändringar, inte mot en operatör som medvetet går runt det. Det är acceptabelt eftersom operatören är Robin, men det är skälet till att **okända klienter alltid kräver lösenord + OK**.

## Reläet: åtgärder

### Yta
- **En port** (51981, TCP + UDP). Inget webbadmin, inga andra tjänster.
- Binärt protokoll. Före inloggning accepteras bara handskakning och `OperatorLogin` / `HostHello` / `Enroll`. Allt annat stänger anslutningen.
- Max ramstorlek före inloggning: 4 KB. Handskakning måste vara klar inom 5 s.

### Roller
- `ClientCert` har en roll som ingår i signaturen: **Admin** (Robin) eller **Helper**. Bara Admin får godkänna eller spärra klienter och hostar, publicera spärrlistor och läsa Relay log. Reläet kontrollerar rollen på varje meddelande, och klienten döljer dessa knappar för Helper.

### Gamla hostar får aldrig fastna
- Även när reläet nekar en host (t.ex. för gammal protokollversion) skickar det senaste host-versionen, både i `ServerHello` och i `Refused`. Hosten uppdaterar sig då från GitHub. `ServerHello`-fälten `proto_version` och `latest_host_version` är frysta för alltid.

### Inloggning och brute force
- Operatör: klientcertifikat signerat av rotnyckeln + signatur över en slumpad utmaning + TOTP. Utmaningar används en gång (skydd mot replay).
- Misslyckade inloggningar: exponentiell väntetid per IP och per klientnyckel. Efter 10 misslyckade på en timme blockeras IP:n automatiskt i 24 h och syns i Relay log.
- Klientcertifikat har ett utgångsdatum (1 år) och kan spärras. Klienten varnar 30 dagar innan.
- **Spärrlistan** signeras av operatörs-CA:n och har ett stigande löpnummer och en giltighetstid på 7 dagar. Klienten signerar om den automatiskt varje dag. Hosten sparar högsta löpnumret den sett och vägrar äldre listor. Är listan äldre än 7 dagar behandlar hosten alla **Direct**-klienter som **Approve login** tills en färsk lista kommer. Ett relä som tiger kan alltså inte hålla en spärrad nyckel vid liv.

### Nyckelhierarki
| Nyckel | Var | Signerar |
|---|---|---|
| **Rotnyckel** | Strikt offline (USB i en låda), aldrig på Robins vardagsdator | Host-releaser, operatörs-CA:n, `RelayConfig` |
| **Operatörs-CA** | Robins dator, lösenordsskyddad | Klientcertifikat, spärrlistor, godkända hostar |
| **Relä-identitet** | Reläet (krypterad med `data_key`) | Reläets TLS-certifikat. Det är *denna* nyckel som pinnas, inte TLS-certifikatet. |

Om Robins dator komprometteras kan angriparen alltså skapa klienter (som ändå möter lösenord + OK på okända hostar), men **inte** skicka ut uppdateringar. Operatörs-CA:n kan bytas ut med rotnyckeln.

### Första kontakt (enroll och nya hostar)
Koden **skrivs in**, den jämförs inte bara med ögonen. En kod som räknas fram ur en nyckel och bara jämförs kan förfalskas: ett övertaget relä provar nya nycklar tills koden stämmer, och för 6 siffror tar det sekunder. I stället är koden ett engångslösenord i en SPAKE2-kontroll direkt mellan de två parterna (genom Noise via reläet). Den som inte kan koden får exakt en gissning per försök (1 på 1 000 000), och efter 3 fel visas en ny kod.
- **Ny klient**: visar en kod på 6 siffror. Robin skriver in den i sin klient (Relay log → Accept). Först när SPAKE2-kontrollen mellan de två klienterna lyckats signeras den nya klientens nyckel. `Enroll` begränsas per IP.
- **Ny host**: installern visar Host ID och en kod på 6 siffror. Robin får kortet "New computer … wants to join" i sin klient, skriver in koden som han får per telefon och klickar Accept. Först när SPAKE2-kontrollen med hosten lyckats signeras hostens nyckel av operatörs-CA:n. Klienten litar bara på signerade hostnycklar, så reläet kan inte skjuta in en falsk host.

### Hostar
- En ny host som registrerar sig hamnar som **väntande** i Relay log. Robin godkänner den med koden (se ovan). Hosten visar "Waiting for approval" och registrerar om sig själv om den har tagits bort efter 24 h.
- Max antal nya registreringar per IP och timme.
- En host kan bara prata med reläet om sig själv. Den kan inte lista eller nå andra hostar.

### Överbelastning
- Gränser för samtidiga anslutningar: per IP, totalt, och för ej inloggade.
- Token bucket för meddelanden per anslutning. Bandbreddsgräns per session.
- Begränsat minne per anslutning. Inga obegränsade köer.

### Lagring
- SQLite i volymen `relay-data`. Relä-identiteten och TOTP-hemligheterna krypteras med `data_key`, som ges via Docker secret, inte via miljövariabel eller i bilden. **`data_key` måste säkerhetskopieras separat**, annars går en återställd databas inte att läsa.
- Systeminfo (Windows-version, väntande uppdateringar) skickas bara end-to-end. Reläet ska inte veta vilka datorer som saknar uppdateringar.
- Inget sessionsinnehåll lagras någonsin. Historik och IP-adresser sparas i 90 dagar.

### Flytt eller förlust av reläet
- Hostarna har en lista med reläadresser och tar emot `RelayConfig` (nya adresser och ny relä-identitet) **signerad av rotnyckeln**. Byter Robin server eller IP signerar han en ny `RelayConfig` och skickar ut den via det gamla reläet. Om det gamla reläet är borta kan den anges manuellt på hosten.
- Efter en återställning från backup återanvänder klienten den senaste signerade spärrlistan. Hostarna behåller sitt högsta löpnummer och registrerar om sig om reläet inte känner igen dem.

### Container
Se [deploy/docker-compose.yml](../deploy/docker-compose.yml):
- Statiskt länkad binär i en minimal bild (distroless), körs som icke-root.
- Skrivskyddat filsystem utom datavolymerna, `cap_drop: ALL`, `no-new-privileges`.
- Gränser för minne, CPU och antal processer. Health check och automatisk omstart.
- Basbilden låses med digest.

### Servern
- Brandvägg: bara 51981 (TCP/UDP) och SSH öppet. SSH med nyckel, inte lösenord.
- Automatiska säkerhetsuppdateringar av OS:et.
- Backup av `relay-data` till en annan plats (se operations.md).

### Kodkvalitet
- `#![forbid(unsafe_code)]` i reläet.
- `cargo deny` i CI (sårbarhetsdatabasen RustSec, licenser, källor; se `deny.toml`). `Cargo.lock` checkas in.
- Fuzzning av protokollparsern (`cargo fuzz`, målen i `fuzz/`): körs en kort stund i CI på varje push. Före första skarpa release ska den köras betydligt längre.

## Hosten: åtgärder

- Okända klienter: alltid ID + lösenord (PAKE) + OK. 3 fel lösenord → 5 min spärr för den klienten och nytt engångslösenord.
- Åtkomstinställningar (klienter, terminal, reläadress, autostart) kräver admin och är **låsta så länge en session pågår**.
- Fjärrterminal (PowerShell) är **av** som standard och kan bara slås på av admin när ingen är ansluten.
- "Asked to be added": en signerad klient kan be om att bli tillagd **bara när ingen session pågår**. Max en förfrågan per klient och timme. Kan stängas av.
- **Uppdateringar**:
  - Signaturen täcker produkt, arkitektur, version, sha256 och lägsta version, så att fält inte kan blandas. Reläet erbjuder aldrig en äldre version än den installerade.
  - A/B-installation: den nya versionen installeras bredvid den gamla. En vakt startar den och går tillbaka lokalt om den inte når reläet inom 5 minuter.
  - Uppdateringar installeras aldrig under en session.
  - Själva uppdateringsprotokollet hålls bakåtkompatibelt så att det fungerar även efter protokollbyten.
  - Klienten markerar hostar som ligger efter (skydd mot att reläet håller inne uppdateringar).
- **Lokal kanal tjänst ↔ agent/UI** (named pipe):
  - Två ändpunkter. *Användarkanalen* (alla inloggade användare) tar bara emot Deny, Block och Disconnect. *Adminkanalen* kontrollerar att anroparen är förhöjd admin.
  - Godkännanden (Allow) tas bara emot från den agent som tjänsten själv startade, som visar sig med en ärvd hemlighet. Ett annat program i sessionen kan alltså inte skicka "Allow".
- **Godkännanderutor** (Allow, Add):
  - Ingen förvald knapp, och knapparna går att klicka först efter 1 s. Den som skriver i ett annat fönster kan alltså inte godkänna av misstag med Enter.
  - "Ingen session pågår" kontrolleras igen när Add klickas.
  - Add föreslår Approve login, aldrig Direct.
- **Ärligt**: på hemdatorer är huvudkontot oftast administratör. Admin-kravet skyddar då mot misstag och mot andra konton på datorn, inte mot den som sitter vid datorn.

## Publikt repo
- Koden och releaserna ligger i **ett publikt GitHub-repo**. Inget hemligt får finnas där: rotnyckeln, operatörs-CA:n, admin-filer, `.env` och `deploy/secrets/` checkas aldrig in.
- Reläets adress finns varken i koden eller i bygget. Den **skrivs in** i installern och i klienten. Relä-fingeravtrycket sätts tills vidare in vid bygget från en Actions-variabel.
- En inskriven adress får aldrig ge "lita på första kontakten" (TOFU). Då kan någon i samma nätverk utge sig för att vara reläet. Hosten och klienten ska kontrollera reläets identitet **innan** de skickar något (nyckel, signatur, TOTP). Hur det görs utan fingeravtryck i bygget är en öppen fråga, se förslaget i protocol.md.
- CI kör secret scanning (t.ex. gitleaks) på varje push. GitHubs egen secret scanning och push protection ska vara påslagna.
- Säkerhetsproblem rapporteras privat via GitHubs "private vulnerability reporting" (se SECURITY.md).

## Installation och uppdateringar via GitHub
- Installer och uppdateringar publiceras **bara på GitHub Releases**. Reläet säger bara "version X finns". Ett övertaget relä kan alltså inte dela ut en falsk installer.
- Varje release har ett manifest signerat av rotnyckeln. Hosten hämtar filen och manifestet från en inbyggd GitHub-adress, inte från en adress som reläet anger, och kontrollerar signatur och sha256 innan installation.
- GitHub-kontot ska ha tvåfaktorsinloggning (helst passkey eller säkerhetsnyckel). Release-filer laddas upp av Robin, inte av en automatisk CI med bred token.
- Kvarstående: installern är inte Authenticode-signerad, så SmartScreen visar "Unknown publisher" vid första installationen. Robin bör hjälpa till eller förklara det vid installationen. Kodsignering rekommenderas längre fram.
