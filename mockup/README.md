# Mockup: ny design (platt och färgstark)

Live-version (canvas): https://claude.ai/artifact/PfRQouhgVvcopCeQ4baJgi

Filerna här är källan till canvasens fyra skärmar (`.dc.html`, Design-format). De är en referens för designen, inte färdig kod, och kräver canvasens körmiljö för att visas exakt.

| Fil | Skärm |
|---|---|
| `Main.dc.html` | Host: redo (ID på en rad, engångslösenord, Ask before control, Unattended access med lista över tillåtna klientnycklar + Add key) |
| `HostRequest.dc.html` | Host: inkommande anslutning (See my screen alltid ikryssad och gråad, Decline / Accept, nedräkning) |
| `Client.dc.html` | Klient: en kolumn – New connection, My computers (kompakt lista), My access key |
| `Session.dc.html` | Klient: session – statuspill i verktygsfältet (Mbit/s, ms, fps, läge) som fälls ut till Frame rate 15/30/60/Auto och Optimize for Speed/Balanced/Quality; ikonknappar för filer, Ctrl+Alt+Del, helskärm; ingen chatt |

Namnet "beam" i mockupen är en platshållare – produkten heter VoidDesk.

## Färger och typsnitt

- Bakgrund `#F4F3EF`, kort `#FFFFFF`, kant `#E3E1DA`, text `#16133A`, dämpad text `#5B5873`
- Primär `#3B4CFF`, gul `#FFC21A`, orange `#FF7A1A`, rosa `#FF5FA2`, lila `#B9A6FF`, grön `#22A877`
- Ljusa toner för taggar: grön `#DDF5EC`/`#0E6B4A`, gul `#FFF3C4`/`#7A5A00`, rosa `#FFE0EC`/`#A3215A`, lila `#ECE6FF`/`#4B3AA8`
- Sessionen är mörk: `#16133A` bakgrund, `#221E4A` paneler, `#2C2858` knappar
- Rubriker Bricolage Grotesque 700, brödtext Inter, ID/nycklar/siffror JetBrains Mono
