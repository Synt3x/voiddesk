# Mockup

Live-version (canvas): https://claude.ai/artifact/E8ngTgoh824rFv6qdgRiVH

Designreferensen för VoidDesk. Bygger på beslutet "Product check: ny design" i `docs/decisions.md`. Filerna är `.dc.html` i Design-format, en referens och inte färdig kod. **Allt är mörkt** (host, klient och session), se färgerna nedan. Typsnitt: Bricolage Grotesque för rubriker, Inter för brödtext, JetBrains Mono för ID:n, nycklar och siffror.

| Fil | Skärm |
|---|---|
| `Main.dc.html` | Host Home: ID på en rad, engångslösenord, fällbar "Unattended access" med nycklar (Direct / Approve login / Blocked), ta bort = direkt + Undo, Add key (admin, låst under session). Ingen "Ask before control". |
| `HostSettings.dc.html` | Host Settings: Sharing: Share system audio (på), Show when I was last active (på), Start with Windows, Remote terminal (admin), Relay (admin), låst under session. |
| `HostRequest.dc.html` | Inkommande förfrågan: See my screen krävs (gråad), Hear system audio (ikryssad som standard, kan kryssas ur), avböjs efter 30 s. |
| `Client.dc.html` | Klient: flikar Computers / Relay log (badge) / Settings. New connection, My computers med favoriter överst, grå rad "Active … · anteckning", ⋯-meny (Edit note, Rename, Remove from list + Undo), offline nedtonad. My access key. |
| `Session.dc.html` | Session: pill "Auto · Auto" som fälls ut med Mbit/s, ping, fps, codec; Frame rate 15/30/60/Auto; Optimize for Auto/Speed/Balanced/Quality; "Saved for <dator>". Ikonknappar för ljud (popover "Remote audio": mute/unmute och volym 0–100 %, steg 5, standard 70 %), filer, Ctrl+Alt+Del, helskärm. Ingen chatt. |

## Färger (mörkt tema överallt)

- Bakgrund `#16133A`, kort `#221E4A`, kanter `#38336B`, avdelare och knappar `#2C2858`
- Text `#FFFFFF`, dämpad text `#B7B3D6`
- Accent och aktiv flik `#FFC21A`, primärknapp `#3B4CFF` med vit text
- Taggar (bakgrund/text): grön `#173D3A`/`#5FE0AE`, gul `#3D3420`/`#FFC21A`, rosa `#4A2040`/`#FF8DBE`, lila `#2F2A66`/`#C9BDFF`
- Hostens ID visas i gult. Undo-toasten är inverterad (ljus på mörkt).
