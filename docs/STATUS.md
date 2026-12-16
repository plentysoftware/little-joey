# Little Joey: status

## Version

**Released: 0.1.0 (beta), 16 December 2026** (GitHub pre-release `v0.1.0`, three APKs, VERSION_CODE 10: 101 armv7, 102 x86_64, 103 arm64). App ID `org.plentysoftware.littlejoey`. On Plenty Core 0.28.0. Its own F-Droid repo: https://littlejoey.plentysoftware.org/ (fingerprint `35ad9730b55364f48ce48602eb31519b30dea5ba7abdb646788415fb89d772a5`; the repo key is the `FDROID_KEYSTORE` secret, rebuilt by `fdroid-repo.yml` after each Release run). No older releases to delete. **Plenty Connect sync needs Plenty Connect 0.32.0** (released 16 Dec, Rust server: the `littlejoey` collection, log only, the live channel `POST /api/v1/live`, the web page's entry showing nothing of the baby's; the Node draft `joey-connect`, PR #3, closed for the Rust port). An older server answers `unknown-collection` and the app tries again later. Goal: in testing by mid-January 2027.
- **Plenty Software row (17 Dec):** Settings › Help's Plenty Software row opens plentysoftware.org (it only logged "not here yet"); `rust` 52d0f17, Build 49861750201 green. Core's `housekeeping-core` makes it work without the case (`Tapped::Open`); add `Tapped::Open(url) => phone.open_link(&url)` when this app takes that Core. Reaches `main` at the next update.

## Part A (laptop, 16 Dec 2026)

- **Pass 1 (done):** the outline (`docs/outlines/`, also in the inbox), the handover 3.0.0 and the 37 designs.
- **Pass 2 (done):** the engine (`crates/littlejoey`), 70 tests: records with unknown fields kept, timers (start and paused spans, sides, two phones, Still running?, Stop at…), days and totals with the midnight split, next side, nap or night, ages and corrected age, night look's every rule, the stash, the feed-gap nudge and quiet hours, night shifts with Swap tonight, Already logged, log only, Last 24 hours, Usually feeds about now, WHO growth bands, settings with the phone-only list, CSV rows, Baby Buddy both ways, Today's and Timeline's words, the timer notification, the safety rule on every word.
- **Pass 3 (done, Build green at e7bcad6, three debug APKs):** Plenty Core's pieces on `joey-core`; `crates/logic` (the store, changes with Undo and the bin, the timer notifications, Plenty Connect's round, Need a hand?, Settings pages); `crates/app` (first open and its two steps, Today with timer cards and tiles, the Feed, Nappy and Log something else panels, the bottle, the breastfeed timer, Timeline with search and delete, Trends' numbers, More with Need a hand? and Night look, Settings in the family order, the bin, a pasted join link); `android/` (manifest with the listening service, NFC filter, `proguard-rules.pro`); `build.yml`, `release.yml`.
- **Pass 4 (done):** Plenty Connect on `joey-connect` (draft PR #3, Node server): the collection and app, a child's records following the child, log only, the live channel. Test and blackbox green on GitHub (20c7a28).

- **Second pass (16 Dec):** the engine's `pages` and `forms` (More's hubs and pages and the short forms as data, tested: 75 tests); Family (who's on, Need a hand?, while you were away, pinned note, who looks after them, key info), Health (growth with the WHO middle line and band, medicines, vaccines, visits; hidden for log only), Feeding (stash with Use and Thaw, formula and stock, solids, pumping), Memories, Last 24 hours (Call Healthdirect opens the dialer), Night shifts with Swap tonight, Feeding both, the feeding light (screen kept on, brightness slider), Babysitter mode (asks before leaving), Bub's here! and every short form (one Save, "Save your changes?"); a child's page and who looks after them (Plenty Core's share sheet with a Log only chip); Your data (backup, bring back, CSV, Baby Buddy both ways, the nurse or GP PDF), a backup a day kept 7; App lock; Make it yours with Colour ideas and the colour picker; the widget, four Quick Settings tiles, three shortcuts, NFC stickers (write one that logs a wet nappy); night look following the phone's dark mode.

- **Third pass (16 Dec):** Routines and white noise (white, rain, fan, shush and heartbeat made in Rust, played through AAudio, stopping after 45 minutes; the bedtime checklist; what helped them settle); Teething and potty on their own page; the baby book (every first, moment and journal entry with its photo, an A4 PDF) and the monthly photo card (the photo with "N months old" and the day, a one-page PDF; the original kept); photos on moments through Android's photo picker (JPEG, where it was taken removed, kept by hash); Plenty Core's time picker in every form; NFC stickers for every one-tap log (wet, dirty, bottle, feed, sleep, pump, tummy time); backups into a folder the person picks (and the app's own folder), newest 7 in each.

## Part B: the Pixel check (16 Dec 2026, Build green at 24f20d7, run 49790239020)

Checked on the Pixel 9a with a made-up household on a test Plenty Connect server (the joey-connect worktree, a temp folder, adb reverse; person A on the phone, B and C from the laptop with signed calls). Only text was read from the screen: the debug build hides itself from screenshots and the phone's status bar shows real notifications, so no screenshots were kept.

- **Checked, worked:** first open and Step 1 and 2; Today, the feed timer (start, pause, carry on, Done) and its notification buttons with the app closed (Carry on); Sleep timer and Woke; Nappy; Timeline, Trends; More's Last 24 hours, Family, Health (growth form, Medicines page), Feeding, Memories (a moment with a photo from the file picker, the baby book and the monthly card both reached the share sheet, cancelled); Night shifts and its form; Routines and white noise (started and stopped inside 1.1 s, from logcat); the feeding light (screen kept on, off on tap); Babysitter mode (asks before leaving); a child's page; Your data (nurse or GP PDF, CSV and Baby Buddy reached the share sheet, cancelled); App lock's setup (no PIN entered); Make it yours and Colour ideas; Privacy; Night look toggle; the widget, four tiles and three shortcuts exist (the Nappy shortcut opens and logs a wet nappy at once); NFC stickers up to "Hold a sticker to the back of the phone now"; time pickers sit inline in the forms.
- **Sync, one phone:** a feed started on the phone and stopped by B (carer) showed on the phone within about a second (the live channel); Need a hand? from B reached the phone with the app closed and "Get Need a hand?" on, with an I'm coming button; C (log only) added a record, and could not delete A's (view-only) while B could.
- **Fixed (4 pushes, all green):** Plenty Connect, Backups and Permissions pages were missing (rows did nothing and piled up the Back stack); a pasted link never refreshed who is on the server, so sharing showed a nameless person (now hello on joining and on every sync); the share sheet's fourth chip was off the card (chips are now Off, View, Log, Edit); the live channel only started at app launch (now also after joining); Get Need a hand? straight away never started listening by default (now on once a child is shared); Note and Solids on Today saved an empty entry (now open their forms); Nappy had no Add details (new form: how wet, dirty, colour, rash, cream, time, note); a picked backup folder got no copy until the next day (now at once, and the page refreshes); Privacy said "doesn't go online" (now names Plenty Connect); "1 feeds" and "0 mL" on a breastfeed in Last 24 hours; an empty Today now says how to add a child.
- **Not built, found:** **Phone-to-phone sync (Other ways to sync, pairing by QR) is not built.** Its row and Step 2's card are hidden for now so they aren't dead ends. It needs Core's phone-sync runner wired in as Recipes did (held, suggested next).
- **Not checked, and why:** the timer notification's Done and Switch side (the notification shade can't be read without showing Declan's other notifications, so only Carry on was tapped); tapping I'm coming (same reason; its answer path is in the logic tests); Feeding both (needs two children shared; not tried); the NFC tap itself (no sticker; the tap handling `more::opened` has no unit test, only the engine's `act::nappy` etc. do); adding the widget and tiles (not put on Declan's home screen); the Today empty-state hint after the fix; Home Assistant (held).
- **Small things left:** the first timer's notification waits until the next change when notification permission is asked at the same moment; "Home Assistant on Today" tracker row shows though Home Assistant is held; the Backups page's description still mentions a password; in lists, "Alice started it" shows on your own timer.

- **Fix pass after part B (16 Dec):** photos (moments and the monthly card) come only through Android's photo picker (Plenty Core's new `files::Pick::Image`: `ACTION_PICK_IMAGES` on Android 13+, and 11 and 12 with the picker's update; the gallery's own pick on older phones), never the file picker whose Recents showed file names; **Sync with another device** is wired on Plenty Core's runner (pair by QR code with the six-digit check, Sync now, a sync every hour in the background, unpair; skipped while joined to Plenty Connect, which keeps things in step) and its row and Step 2's card are back; the first timer's notification shows as soon as notifications are allowed; "Home Assistant on Today" is hidden while Home Assistant is held; the Backups page no longer mentions a password; your own timer no longer says who started it; the NFC tap handler moved into the logic (`act::sticker`, which `more::opened` calls) with a test for every sticker; Feeding both covered by engine and logic tests (two children, a timer and a notification each, Done on one leaves the other running).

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
- Phone-to-phone sync (pairing by QR code): suggested next, wired as Recipes did on Core's phone-sync runner.
- Imports from other trackers beyond Baby Buddy and CSV: suggested only those with a file a person can get.

## For the Plenty Core chat

- **Photos through the file picker in other apps** (found 16 Dec, the file picker's Recents shows the person's own file names): Plenty Budget (receipts, `receipts.rs`), Plenty Camera (Scan from a photo, `Pick::Open("image/*")`), Plenty Notes (`note.rs`), Plenty Plants (`Pick::OpenMany("image/*")`), Plenty Recipes (`pick_photos`, `Pick::Open("image/*")`), Plenty Wallet (`adding.rs`); Plenty Files too (its own picks). Suggested: move each to `files::Pick::Image` (joey-core b13d71b).

- `joey-core`: `share::log_people`/`with_log`, `plenty_sync::live`, the shell's `listen` and `nfc`, `theme::Overlay`, `apply_theme_over`, `make_it_yours_with`. Not merged, no version bump.
- Second pass: `screen::phone_dark`/`dark_since`, `<queries>` list Little Joey, `ShareSheet` takes a `log-label` (log only chip). Done on `joey-core`.

## Open questions

None new.
