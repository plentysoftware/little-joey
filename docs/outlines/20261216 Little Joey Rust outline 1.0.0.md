20261216 · Little Joey Rust outline · 1.0.0

# Little Joey 0.1.0 in Rust: the outline

**For:** Declan, and the next helper. **From:** the Little Joey helper, 16 December 2026, after reading the design handover 3.0.0, the family review answers (14 Dec), the new apps and privacy answers (16 Dec) and the rebuild playbook 1.0.0. **Builds:** Little Joey 0.1.0 (beta), a new app, on Plenty Core. Every answer already given is reused; nothing here is a new question unless it's in §12.

## 1. What changes from the handover (Declan's answers of 16 December)

| Handover said | Now | Why |
|---|---|---|
| Daycare link (5.16, 8.5, 12.2 #4): a web log form on Plenty Connect | **No daycare link.** Daycare installs Little Joey on their own phone and joins as a **Log only** person for one child | Answer 2: Plenty Connect's web page shows nothing but that the data is there, with Download |
| Web page Today view per child (12.2 #6) | The web row shows only that Little Joey's data is there (counts, last sync, backup) with Download | Answer 2 |
| Need a hand? reaches the other phone on its next sync | Settings › Notifications gets **Get Need a hand? straight away** (on when a child is shared): a quiet "Listening for Need a hand?" notification keeps the live channel open. Off: it arrives within 15 minutes | Answer 4 |
| Wear OS (15 Q2) | Not in 0.1.0; the lock-screen notification shows on a paired watch | Answer 5 |
| What this app sends defaults | Everything on, and everything is in the Plenty Connect backup | Answer 6 |
| Privacy pieces | Only those that fit: App lock, Hide from screenshots (on), What leaves this phone, Going online (Plenty Connect, Home Assistant). No URL cleaner, no scam checks | Answer 11 |
| 15 Q1 NFC | **Yes**, a small shell part (`nfc`), shared with Code Scanner | The handover's recommendation; answer 1 approved new shell parts of the same kind |
| 15 Q3 WHO band | **Yes**: WHO's own `anthro` repository (github.com/WorldHealthOrganization/anthro, GPL-3.0) carries the LMS tables; the app is GPL-3.0, so they ship in the app (weight, length and head, 0 to 5 years, kept weekly) | Licence checked 16 Dec |
| 15 Q4, Q5 | As the handover decided: To Do and Calendar when on the phone, else the app keeps them; days start at midnight | Handover |

## 2. Takeover

None. Little Joey is a new app and no earlier build was ever released (handover §9.1). App ID `org.plentysoftware.littlejoey` (debug `.debug`), app key `littlejoey`, version 0.1.0, version code 10 (× 10 + 1/2/3 per processor), the family's release key (secrets set 9 Dec).

## 3. The repo

`plentysoftware/little-joey` (exists, public, GPL-3.0), branch `rust`, the Recipes shape:

- `crates/littlejoey`: **the engine**, plain Rust, no screens (§5).
- `crates/logic`: the app logic through the `Phone` trait, testable on a computer: what each screen shows, saving with Undo and the bin, sync rounds, Settings pages, notifications and widgets as data.
- `crates/app`: the screens (Slint through `plenty-ui`) and the shell hooks; its own workspace (Slint's screen-reader branch), as every family app.
- `android/`: the Gradle project with the manifest (`org.plentysoftware.shell.PlentyActivity`), the widget and tile stubs, `proguard-rules.pro`.
- `plenty-core` as a submodule (branch `joey-core` until Core is released).
- `.github/workflows/build.yml` (engine and logic tests, licences, app tests, three debug APKs) and `release.yml` (signed APKs per processor, GitHub release; F-Droid's own repo set up by the main session).

## 4. The screens (handover §5, in build order)

1. First open (Core `FirstOpen`, whole-colour logo), Use Plenty Connect?, Step 1 (who: Bub's here or On the way, twins), Step 2 (Just this phone · Sync with another device · Plenty Connect).
2. **Today**: running timer cards, three tiles (Feed, Sleep, Nappy; up to four), the totals line, the pinned note, the + ; twins chips; on-the-way Today with Bub's here!.
3. Quick panels: Feed, Nappy, Log something else (Core `QuickPanel` with a big-button grid).
4. Breastfeed timer, Bottle, Pump, the short forms (one pinned Save, "Save your changes?").
5. Timeline (search, day chips, 24-hour strip, edit, select, bin with Undo).
6. Settings in the family order (§7.1), ending Help, Send feedback, About, Plenty Software; every Little Joey page as data in `crates/logic`.
7. Trends; More and its hubs (Family, Health, Feeding, Memories); Last 24 hours; Night shifts; Feeding both; Already logged; Feeding light; Babysitter mode.
8. Widgets (small, wide), four Quick Settings tiles, three app shortcuts, NFC stickers.
9. Your data: Little Joey backup, CSV, Baby Buddy both ways; the nurse or GP PDF and the baby book (Core `plenty-pdf`).

Night look sits over every screen (§6 Core 3). Bottom bar Today · Timeline · Trends · More, following Back.

## 5. The engine (`crates/littlejoey`), with tests

- **Records** (handover §9.3), one collection `littlejoey` with `kind`, unknown fields kept, `null` clears, missing leaves alone.
- **Timers** (§8.2): start, paused spans and side segments, never a running count; switch, pause, resume, done; next side; two devices changing one timer (last change wins, by rev); "Still running?" at 4 h (feed) and 16 h (sleep); nap or night by start time; Awake for.
- **Days and totals** (§8.3): midnight to midnight in the phone's zone; entries counted on the day they start; sleep split at midnight for Trends; only switched-on trackers; top-ups part of their feed.
- **Ages** (§8.8): weeks then months (and the other two formats), corrected age under 37 weeks until 2 years corrected.
- **Night look** (§8.4): every case (When it gets dark, By time only, Always, Off, the phone's dark mode between midday and `night.from`, the manual switch until the next change point).
- **Milk stash** (§8.6): oldest in date first, fridge before freezer, thaw gives 24 h, use-by from `stash.useBy`.
- **Reminders and nudges** (§8.7): feed gap once, formula hour-old, medicines at set times, quiet hours (Need a hand? and timers ignore them), to whoever is on with night shifts.
- **Already logged** (§8.9): same child, same kind, a different person, within 5 minutes; medicine at any gap under 4 hours.
- **Sharing** (§8.5): who can do what with a child's records: owner, Can edit, View only, **Log only** (add entries and see Today for that child; never change or delete others' entries; no Health, Memories or Trends).
- **Last 24 hours**, **Usually feeds about now** (labelled "From your own records. Not advice."), **growth bands** (WHO LMS, 3rd to 97th, "It isn't a target").
- **Settings keys** (§7) with the phone-only list (a test checks Stays on this phone's words against it).
- **CSV** (formula guard) and **Baby Buddy** both ways; imports check every value and never crash.
- **The safety rule** (§8.1): a test reads the words list and fails on "dose" outside the ⓘ texts and the "never doses" lines.

## 6. Plenty Core pieces (branch `joey-core`, worktree `~/plenty/plenty-core-joey`; the main session releases Core)

Checked against Core 0.26.0 (main) and every branch name, and Talk's work in progress (`telecom`, `roles`, `screening`, `incall`), so nothing clashes.

| # | Piece | Where | Shared with |
|---|---|---|---|
| 1 | **Running timer notification:** already there: `notify::Notice` keeps going, counts up by itself (`clock`), has three buttons that reach Rust. Nothing new. | shell `notify` | Clock, Recipes, Health |
| 2 | **Log only** in shares: `=log` read and written beside `=edit` and `=view` without a new `Right` (To Do matches on `Right`, so a new variant would break it): `share::log_people`, `Share::parse` reads `log` as view, `share::with_log` writes it | `plenty-model` | any app with a log level later |
| 3 | **The live channel's client:** a long poll on `/api/v1/live` through the same signed, sealed request as sync (no new framing); "changed" pulls at once; nudges handed to the app; backs off when the server lacks `live` | `plenty-sync::live` | Find |
| 4 | **Listening in the background:** a quiet foreground service ("Listening for Need a hand?") that keeps the live channel open while the switch is on, started again after a restart | shell `listen` | Find |
| 5 | **NFC sticker read:** the app's activity receives Android's NFC intent for its own `plenty-<app>:` text records; Rust gets the text; writing a sticker from Settings | shell `nfc` | Code Scanner |
| 6 | **A theme layer:** `Theme::overlay` lays an app's colours over the person's theme at runtime with the contrast rules still applied (night look) | `plenty-ui::theme` | — |
| 7 | **The app's own colour presets** row in Make it yours (Colour ideas) | `plenty-ui::settings` | any app |
| 8 | **Big-button grid** for quick panels (two big, a 2 × 2 and a 3-column grid, each with a line under it) | `plenty-ui` `BigGrid` | Health, Clock |
| 9 | Charts: check `chart` (bar, line with a band, day strip); add only what's missing. Share as a picture and the PDF piece: `plenty-pdf` exists; a picture of a card comes with the charts | `plenty-ui` | Budget, Weather, Health |

## 7. Plenty Connect (branch `joey-connect`, the Node server that runs today, and the Rust server beside it)

1. `littlejoey` in the collections ("Little Joey: children, entries, timers and family notes") and the app list (key `littlejoey`, name "Little Joey", syncs "children, entries, timers and family notes").
2. **Per child:** a record with `childId` follows its child, as a to-do follows its list (`CHILDREN.littlejoey = ['littlejoey', 'childId']`, the child itself is the container `kind: 'child'`).
3. **Log only** (`<person>=log`): may add records under that child and change or delete only what they added; reads the child and its entries (the app hides Health, Memories and Trends for them); never changes the share. Old apps never see it (only on `littlejoey` children).
4. **`live` in `hello.features`:** `POST /api/v1/live` with the last change number: the answer comes as soon as something this person can see changes (or after 25 seconds with nothing), with the collections that changed and any Need a hand? for them. One waiting request per device.
5. Recently deleted, downloads and backups take the new collection like any other. The web page row: counts, last sync, Download (answer 2).
6. Home Assistant sensors and buttons per child: held for after 0.1.0 (§11).
7. Black-box tests for each; Declan updates his server from exact steps when Little Joey 0.1.0 is released.

## 8. The non-Rust parts

Only the shell's: notifications, the listening service, NFC, widgets and the tile, shortcuts, exact alarms, brightness and keep-on, the dialer intent. The app itself has no Kotlin or Java (the manifest stubs are one-line classes).

## 9. Crates

`jiff`, `serde_json` (Core's), `csv` through Core, `plenty-pdf`, `plenty-photo`, `zip`. White noise generated in Rust through Core's `plenty-audio`. WHO tables (GPL-3.0, `anthro` at commit b776d8a) and the NIP schedule (health.gov.au, public information) as data files in the engine.

## 10. How long, how much

- Part A (laptop): this outline, the engine with tests, the Core pieces, the logic, the app's first screens and the Android project with a green GitHub build, Plenty Connect's pieces with green tests: one long session.
- Part B (the Pixel): every screen, two phones on a test Plenty Connect (start a feed on one, stop it on the other; Need a hand?; a log-only person), screenshots, fixes.
- Then the remaining screens (§4 items 7 to 9) in one or two more sessions. Beta in testing by mid-January is on track if part B starts this week.

## 11. Held, each with the suggestion being built

- **Home Assistant** sensors and buttons: after 0.1.0 (needs an admin's ticks on the server; nothing else depends on it). Suggestion: 0.2.0.
- **Other trackers' imports** (Huckleberry, Glow, Nara…): most have no file export a person can get; Baby Buddy and CSV are built. Suggestion: add any that turn out to have a file.
- **Share as a picture** and the **baby book** come after the core screens; the nurse or GP PDF first.

## 12. Truly new questions

None. (The daycare link's replacement, Need a hand?'s switch, the watch and syncing everything were all answered on 16 December.)
