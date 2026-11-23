# Mockup 2: efter product check

Live-version (canvas): https://claude.ai/artifact/E8ngTgoh824rFv6qdgRiVH

Ersätter `mockup/` som referens. Bygger på beslutet "Product check: ny design" i `docs/decisions.md`. Samma färger och typsnitt som i `mockup/README.md`.

| Fil | Skärm |
|---|---|
| `Main.dc.html` | Host Home: ID på en rad, engångslösenord, fällbar "Unattended access" med nycklar (Direct / Approve login / Blocked), ta bort = direkt + Undo, Add key (admin, låst under session). Ingen "Ask before control". |
| `HostSettings.dc.html` | Host Settings: Share system audio (av), Show when I was last active, Start with Windows, Remote terminal (admin), Relay (admin), låst under session. |
| `HostRequest.dc.html` | Inkommande förfrågan: See my screen krävs (gråad), Hear system audio (av), avböjs efter 30 s. |
| `Client.dc.html` | Klient: flikar Computers / Relay log (badge) / Settings. New connection, My computers med favoriter överst, grå rad "Active … · anteckning", ⋯-meny (Edit note, Rename, Remove from list + Undo), offline nedtonad. My access key. |
| `Session.dc.html` | Session: pill "Auto · Auto" som fälls ut med Mbit/s, ping, fps, codec; Frame rate 15/30/60/Auto; Optimize for Auto/Speed/Balanced/Quality; "Saved for <dator>". Ikonknappar för ljud, filer, Ctrl+Alt+Del, helskärm. Ingen chatt. |
