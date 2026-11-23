# Beslutslogg

Nyast först. En post per beslut.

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
- **Beslut:** Användarna är familj och vänner (testnivå), men design och texter ska hålla kund-/företagsnivå. Blackout-designsystemet används för klient och host.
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

## 2026-11-23 – Bara hosten distribueras och uppdateras via reläet
- **Område:** Releaser
- **Beslut:** Robin laddar upp signerade host-versioner till reläet. Hostarna kontrollerar signaturen och uppdaterar sig själva (ingen nedgradering). Reläet har en nedladdningssida för nya användare. Klienten distribueras inte via reläet.
- **Nivå:** TEST

## 2026-11-23 – Tre åtkomstlägen på hosten
- **Område:** Säkerhet / host
- **Beslut:**
  1. **ID + lösenord + godkänn** – standard.
  2. **Godkänn** – användaren klickar Allow, inget lösenord.
  3. **Direkt** – inget godkännande, men bara för klienter som hosten själv har litat på tidigare (via läge 1). Reläets signatur krävs alltid men räcker aldrig ensam.
  I alla lägen visas en banner med "Disconnect" medan någon är ansluten. Bara administratör på datorn kan byta läge, och det går aldrig att byta från klienten.
- **Varför:** Robin hjälper vissa regelbundet och vill slippa godkänna varje gång, utan att ett intrång på reläet ger direkt åtkomst.
- **Invändning:** Claude föreslog att läge 3 inte får lita på enbart reläets signatur. Robin höll med.
- **Nivå:** TEST

## 2026-11-23 – Lösenord: engångs + valfritt fast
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
