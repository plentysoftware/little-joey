## Little Joey 0.1.1, a beta with fixes

**Not yet checked on a real phone.** This build passed every automatic check (the tests, and every screen walked through on six emulator screen sizes), but it was released before its hands-on check on a phone. Please report anything wrong.

- **Syncing through Plenty Connect works** with Plenty Connect 0.32.0 or newer (released 16 December). Things logged before joining keep their place: they take this phone's own ids when it joins, so nothing is doubled.
- **Backups carry the recycle bin:** bringing back a backup also brings back what was in the bin, still in the bin.
- **Text boxes open the keyboard only when tapped,** never after a scroll or a drag that started on them (Plenty Core 0.31.1). Back leaves Add a child's first step again.
- **A child's form** is titled with their name and asks "How is Sam fed?"; **Who looks after them** says how a partner or carer gets there when nobody else is in the household yet. A child's page opened from Settings goes back to Settings, and its rows sit evenly spaced.
- The Recycle bin says how long things stay (30 days); Settings › Help › Plenty Software opens plentysoftware.org.
- Built on Plenty Core 0.31.1.

Three APKs: `arm64` for most phones, `armv7` for older ones, `x86_64` for emulators. Also in Little Joey's own F-Droid repo: https://littlejoey.plentysoftware.org/

Not yet: Home Assistant (planned for 0.2.0).
