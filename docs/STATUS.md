# Little Joey: status

## Version

Not released. Building **0.1.0 (beta)** in Rust on Plenty Core, branch `rust`. App ID `org.plentysoftware.littlejoey`, VERSION_CODE 10. Goal: in testing by mid-January 2027.

## Part A (laptop, 16 Dec 2026)

- Pass 1 (done): the outline (`docs/outlines/20261216 Little Joey Rust outline 1.0.0.md`, also in the inbox); the handover 3.0.0 and the 37 designs copied in.
- Pass 2: the engine (`crates/littlejoey`) with tests.
- Pass 3: Plenty Core pieces on `joey-core` (worktree `~/plenty/plenty-core-joey`); `crates/logic`, `crates/app`, `android/`, Build and Release.
- Pass 4: Plenty Connect's pieces on `joey-connect`.

## Decisions made for Declan

- 16 Dec: **No daycare link.** Daycare uses Little Joey on their own phone as a Log only person for one child (Declan's answer 2 of 16 Dec: the web page shows nothing).
- 16 Dec: **Get Need a hand? straight away** in Settings › Notifications, on when a child is shared, with a quiet listening notification (answer 4).
- 16 Dec: no watch app in 0.1.0 (answer 5); everything syncs by default (answer 6).
- 16 Dec: **NFC stickers: yes**, as a small shared shell part (`nfc`), the handover's recommendation (§15 Q1).
- 16 Dec: **the WHO growth band ships**: the tables come from WHO's own `anthro` repository, GPL-3.0, the app's licence (§15 Q3).
- 16 Dec: hospital bag and appointments live in To Do and Calendar when those are on the phone, else in Little Joey; days start at midnight (handover §15 Q4, Q5).
- 16 Dec: no takeover: no earlier Little Joey was ever released.

## Held (each with the suggestion being built)

- Home Assistant sensors and buttons: suggested 0.2.0.
- Imports from other trackers beyond Baby Buddy and CSV: suggested only those with a file a person can get.

## Open questions

None new.
