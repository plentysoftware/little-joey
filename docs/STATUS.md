# Little Joey: status

## Version

Not released. Building **0.1.0 (beta)** in Rust on Plenty Core, branch `rust`. App ID `org.plentysoftware.littlejoey`, VERSION_CODE 10 (APKs 101, 102, 103). Goal: in testing by mid-January 2027.

## Part A (laptop, 16 Dec 2026)

- **Pass 1 (done):** the outline (`docs/outlines/`, also in the inbox), the handover 3.0.0 and the 37 designs.
- **Pass 2 (done):** the engine (`crates/littlejoey`), 70 tests: records with unknown fields kept, timers (start and paused spans, sides, two phones, Still running?, Stop at…), days and totals with the midnight split, next side, nap or night, ages and corrected age, night look's every rule, the stash, the feed-gap nudge and quiet hours, night shifts with Swap tonight, Already logged, log only, Last 24 hours, Usually feeds about now, WHO growth bands, settings with the phone-only list, CSV rows, Baby Buddy both ways, Today's and Timeline's words, the timer notification, the safety rule on every word.
- **Pass 3 (done, Build green at e7bcad6, three debug APKs):** Plenty Core's pieces on `joey-core`; `crates/logic` (the store, changes with Undo and the bin, the timer notifications, Plenty Connect's round, Need a hand?, Settings pages); `crates/app` (first open and its two steps, Today with timer cards and tiles, the Feed, Nappy and Log something else panels, the bottle, the breastfeed timer, Timeline with search and delete, Trends' numbers, More with Need a hand? and Night look, Settings in the family order, the bin, a pasted join link); `android/` (manifest with the listening service, NFC filter, `proguard-rules.pro`); `build.yml`, `release.yml`.
- **Pass 4 (done):** Plenty Connect on `joey-connect` (draft PR #3, Node server): the collection and app, a child's records following the child, log only, the live channel. Test and blackbox green on GitHub (20c7a28).

- **Second pass (16 Dec):** the engine's `pages` and `forms` (More's hubs and pages and the short forms as data, tested: 75 tests); Family (who's on, Need a hand?, while you were away, pinned note, who looks after them, key info), Health (growth with the WHO middle line and band, medicines, vaccines, visits; hidden for log only), Feeding (stash with Use and Thaw, formula and stock, solids, pumping), Memories, Last 24 hours (Call Healthdirect opens the dialer), Night shifts with Swap tonight, Feeding both, the feeding light (screen kept on, brightness slider), Babysitter mode (asks before leaving), Bub's here! and every short form (one Save, "Save your changes?"); a child's page and who looks after them (Plenty Core's share sheet with a Log only chip); Your data (backup, bring back, CSV, Baby Buddy both ways, the nurse or GP PDF), a backup a day kept 7; App lock; Make it yours with Colour ideas and the colour picker; the widget, four Quick Settings tiles, three shortcuts, NFC stickers (write one that logs a wet nappy); night look following the phone's dark mode.

- **Third pass (16 Dec):** Routines and white noise (white, rain, fan, shush and heartbeat made in Rust, played through AAudio, stopping after 45 minutes; the bedtime checklist; what helped them settle); Teething and potty on their own page; the baby book (every first, moment and journal entry with its photo, an A4 PDF) and the monthly photo card (the photo with "N months old" and the day, a one-page PDF; the original kept); photos on moments through Android's photo picker (JPEG, where it was taken removed, kept by hash); Plenty Core's time picker in every form; NFC stickers for every one-tap log (wet, dirty, bottle, feed, sleep, pump, tummy time); backups into a folder the person picks (and the app's own folder), newest 7 in each.

## Not built yet

Home Assistant (held for 0.2.0).

## Decisions made for Declan

- 16 Dec: **No daycare link.** Daycare uses Little Joey on their own phone as a Log only person for one child (Declan's answer 2 of 16 Dec: the web page shows nothing).
- 16 Dec: **Get Need a hand? straight away** in Settings › Notifications, on when a child is shared, with a quiet listening notification (answer 4). Built as Plenty Core's `listen` service.
- 16 Dec: no watch app in 0.1.0 (answer 5); everything syncs by default (answer 6).
- 16 Dec: **NFC stickers: yes**, as a small shared shell part (`nfc`), the handover's recommendation (§15 Q1).
- 16 Dec: **the WHO growth band ships**: WHO's own `anthro` repository is GPL-3.0, the app's licence (§15 Q3); kept every 7th day to 1826 days, read between.
- 16 Dec: hospital bag and appointments live in To Do and Calendar when those are on the phone, else in Little Joey; days start at midnight (handover §15 Q4, Q5).
- 16 Dec: no takeover: no earlier Little Joey was ever released.
- 16 Dec: **the live channel is a long poll** (`POST /api/v1/live`) through the same signed, sealed request as sync, not a WebSocket: nothing new on the wire, it works through every proxy, and it's easy to test.
- 16 Dec: **log only can change and delete only what they logged** (`by` is them); everything else is `view-only`. Log only is read by Plenty Core without a new `Right` value, so apps that match on `Right` (To Do) are unchanged.
- 16 Dec: **Running timers can be turned off** in Android's settings like every notification (family answer 26); the ⓘ says timers still run but only show in the app. The handover said "Always on".
- 16 Dec: times are kept as ms since 1970; a due date as `YYYY-MM-DD`.
- 16 Dec: a finished timer's record goes to the store's bin (so other phones hear it's gone) but never shows in the Recycle bin.
- 16 Dec: night look follows the phone's dark mode when it comes on while the app is open (Plenty Core's `screen::dark_since`); while the app was closed, the clock rule holds.
- 16 Dec (second pass): daily backups go to the app's own folder (`files/rust/backups`, newest 7); Back up now hands the file to Android's share sheet. A picked backup folder comes with Plenty Core's Backups page wiring later.
- 16 Dec (second pass): records not under one child (stash, stock, night shifts, Need a hand?) are shared, at can edit, with everyone who looks after any of your children.
- 16 Dec (third pass): times in the forms use Plenty Core's time picker (starting at now); days are still typed (2027-03-01).
- 16 Dec (third pass): the monthly photo card is a one-page PDF (the photo with the words under it) rather than words drawn onto a copy of the photo: Plenty Core has no way to draw text onto a picture. The original photo is kept as it was.
- 16 Dec (third pass): photos must be JPEG (Android's photo picker hands most photos over as JPEG); where a photo was taken is taken out before it's kept.

## Held (each with the suggestion being built)

- Home Assistant sensors and buttons: suggested 0.2.0.
- Imports from other trackers beyond Baby Buddy and CSV: suggested only those with a file a person can get.
- The Rust Plenty Connect server needs the same pieces before it replaces the Node one: suggested for the Plenty Connect session.

## For the Plenty Core chat

- `joey-core`: `share::log_people`/`with_log`, `plenty_sync::live`, the shell's `listen` and `nfc`, `theme::Overlay`, `apply_theme_over`, `make_it_yours_with`. Not merged, no version bump.
- Second pass: `screen::phone_dark`/`dark_since`, `<queries>` list Little Joey, `ShareSheet` takes a `log-label` (log only chip). Done on `joey-core`.

## Open questions

None new.
