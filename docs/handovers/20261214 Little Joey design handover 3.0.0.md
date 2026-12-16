20261214 · Little Joey design handover · 3.0.0

# Little Joey: design handover

**For:** Claude Code, building Little Joey in Rust on Plenty Core. **From:** the Little Joey design chat, 14 December 2026, after reading the Plenty Software Standard 3.2.0, the app layout sheet 2.2.0, the new-app starter 3.2.0, Little Joey's handover 2.3.0 and card, the 32-page concept designs of 9 December, the simpler redesign of 9 December, and the logo. **Replaces:** `20261214 Little Joey handover 2.3.0.md` (move it to `9-Old/`, with `20261209 Little Joey designs 1.0.0.pdf`).

## Contents

1. Read this first
2. Decisions Declan made
3. The app: what stays the same
4. Today's app against the Standard (new app: skipped)
5. The screens
6. New in this release
7. Settings
8. Rules the engine must keep
9. Data
10. Inventory (the definition of done)
11. Crates (and the shell)
12. For Plenty Core and Plenty Connect
13. Order of work
14. Checks
15. Still open
16. Pictures and where the files go

---

## 1. Read this first

- **The job:** build Little Joey, Plenty Software's baby tracker, as a new Android app in Rust on Plenty Core: every feature in the first release (0.1.0, beta), each able to be switched off. First beta in testing by **mid-January 2027**; the household needs it working and trusted before the baby is due on **1 March 2027**.
- **What it is for:** two parents sharing live, simple at 3am, one-handed in the dark, private, working with no server at all. Before and after birth, twins from day one, never medical advice.
- **Don't change:** the name (Little Joey, also on the home screen), the app ID, the logo, the colours, the four tabs, the safety rule (§8.1), and anything a person sees, without going back to a design chat. Decide anything that follows these designs and the Standard yourself, and log it in `docs/STATUS.md` under Decisions made for Declan.
- **First job:** copy this handover and the pictures into the repo, then an **outline for Declan** (Standard §2: what you'll build, the Plenty Core pieces, the Plenty Connect update, the crates, the non-Rust parts, how long, how much effort, the questions in §15). **Build nothing until he says go.**
- **Where to ask:** write questions in `docs/STATUS.md` under Open questions and put them in the outline. A new screen, a changed design or a new setting goes back to a design chat.
- **Standing rules:** no Claude or AI credit anywhere; commits as `Declan Plenty <support@plentysoftware.org>`; hold reported bugs and ideas until "go"; exact copy-paste commands with real values; plain Australian English, "people" never "users"; Android only (no iPhone work). Little Joey follows the **whole** Standard, though it keeps its own F-Droid repo and brand.

## 2. Decisions Declan made

| Decision | Why / when |
|---|---|
| Name **Little Joey**, also on the home screen; repo `plentysoftware/little-joey` (public, GPL-3.0) | 9 December 2026. "Joey" alone, Pouch, Wee Hours and Roo are taken by baby apps |
| Logo: the joey in the pouch with the footprint progress ring (version A) | 6 December 2026 |
| Terracotta default, with Eucalyptus and Dusk as **Colour ideas**, plus the colour wheel | 6 December 2026 |
| **Every feature in the first release**, each able to be switched off; no staged versions | 9 December 2026, confirmed 14 December 2026 |
| **Simpler, uncrowded design:** four tabs, Today · Timeline · Trends · More, with the extras in More (like Restock) | 9 December 2026; designs 3.0 approved 14 December 2026 |
| **Rust on Plenty Core** from the start (not Kotlin) | 14 December 2026 |
| **One family live channel** in Plenty Connect (`live`), shared with Plenty Find | 14 December 2026 |
| **Night look and Colour ideas are Little Joey's own**, not family-wide | 14 December 2026 |
| **All eleven new features** (§6) are in | 14 December 2026 |
| **First open is one screen, then two steps** (who it's for, sharing) | 14 December 2026 |
| **Carers (can edit, view only, log only) and the daycare link are in the first release** | 14 December 2026 |
| **Night look 7pm to 7am by default, or earlier when the phone's own dark mode comes on in the evening**; people can change it in Settings | 14 December 2026 (rule in §8.4) |
| Sharing order at set-up: Just this phone, Sync with another device, Plenty Connect; nothing marked "Recommended" | 6 December 2026 |
| An "on the way" child has a big **Bub's here!** button that carries details across; names and details editable any time | 6 December 2026 |
| Little Joey keeps its **own F-Droid repo** (like Restock's) and its own page on plentysoftware.org; the website already says "coming soon" | 9 December 2026 |
| 0.x betas go out as soon as every check passes, without waiting for Declan to test | Standing rule |

## 3. The app: what stays the same

| Item | Value |
|---|---|
| Name and home-screen name | Little Joey |
| Made by | Plenty Software (plentysoftware.org), support@plentysoftware.org |
| App ID | `org.plentysoftware.littlejoey` (debug: `org.plentysoftware.littlejoey.debug`) |
| App key Plenty Connect sees | `littlejoey` |
| Signing | The family's one release key. The repo secrets `PLENTY_KEYSTORE_B64`, `PLENTY_KEYSTORE_PASSWORD` and `PLENTY_KEY_ALIAS` were set by Declan on 9 December 2026 (check with `gh secret list -R plentysoftware/little-joey`) |
| Licence | GPL-3.0 |
| Version | 0.1.0 (beta); APKs one per processor, codes × 10 + 1 / 2 / 3 (Standard §15) |
| Android | 8.0 and newer; English (Australian) |
| App colour (bars, icon) | Terracotta `#B95B3F` |
| Accent (things you press) | Apricot `#F2A779` with dark text `#2A1408`; as text on dark, the lighter tint `#F6BE98` |
| Chosen tab's pill | A lighter shade of the bar (`#CF7A5E` drawn), white icon |
| Cards (Little Joey's own screens) | Warm dark `#1C1512`, inner tiles `#2B211C`, on true black |
| Colour ideas | Terracotta `#B95B3F` / `#F2A779` (default) · Eucalyptus `#3F7A6C` / `#F2A779` · Dusk `#6E5A92` / `#F5B98E` |
| Night look | Bars `#2A140C` on `#000000`; amber text `#C98A5C`; buttons `#5A2A14` with `#E0A070`; cards `#140A06`; no white or blue light anywhere |
| Theme | True black by default (Light, Dark, True black in Make it yours) |
| Bottom bar | **Today · Timeline · Trends · More** (icons: sun, list, bars, four dots) |
| Icon | `Little Joey.svg` (in `Designs/`; 512 × 512 `.png` too). Version A is the launcher icon; D (one colour) is the themed icon; the launcher's round crop keeps the ears and footprint |
| F-Droid | Its own repo (set up by the Plenty Connect session, which owns F-Droid) |

## 4. Today's app against the Standard

New app: skipped. (The 9 December redesign's differences from the Standard 3.2.0 were fixed in these designs; the board "Read me first" lists them.)

## 5. The screens

Every screen is 390 px wide in true black, with the frame from Standard §5: app-colour bars with curved corners, the title on the left, icons in order with the cog last on main screens, rounded cards, one accent main action. Pictures are named `20261214 Little Joey NN <screen>.png` (§16). **No pull-up sheets:** the "quick panels" are Plenty Core's quick panel (from the bottom, at most two thirds of the screen, closed by ✕, Back or a tap outside).

### 5.1 First open (`01 First open`)
One screen: the logo, **Little Joey**, the promise: "Feeds, sleeps and nappies stay on this phone. They go only to the people you choose, through your own server or straight to their device. No ads, no tracking, no account." Buttons: **Start fresh** (main), **Bring in a backup**, **Join Plenty Connect** (with the one-colour Plenty Connect logo), then the link **Read the privacy policy** (opens `https://apps.plentysoftware.org/privacy/` and stays here). Plenty Core's `FirstOpen`.

### 5.2 Use Plenty Connect? (`02 Use Plenty Connect`)
Replaces 5.1 when another Plenty app on the phone has joined. "Plenty To Do is already connected to Plenty Family on this phone. Use it here too, and everything of yours comes straight down: no QR code, no backup file." Card: "Connecting as Declan" and "What Little Joey syncs: Children and their entries · Running timers · Moment photos you share · Settings". **Yes, use Plenty Connect** · **No, set it up another way**. While it comes down: "Getting your things from Plenty Family…". After it, the two steps are skipped if the household already has children in `littlejoey`.

### 5.3 Step 1 of 2: Who are we looking after? (`03 Step 1 Who it is for`)
"Step 1 of 2". `Segmented`: **Bub's here** · **On the way**. Rows: Name or nickname (default "Bub"), Born (date), Time, Birth weight, Photo ("Stays on this phone"). For **On the way**: Name or nickname, Due date, and How far along (optional). Then "How is Bub fed?" chips **Breast · Bottle · Both** (default Both) and the line "This only picks which feed buttons come first." Link **+ Twins? Add another child** (adds a second card). **Next** pinned at the bottom.

### 5.4 Step 2 of 2: Share with your partner? (`04 Step 2 Sharing`)
"So when one of you logs a feed, the other's phone shows it." Three choice cards, in this order, nothing marked Recommended: **Just this phone** ("Nothing is shared. Turn sharing on any time.", chosen by default), **Sync with another device** ("Pair two phones with a QR code. They keep each other up to date on the same Wi-Fi. No server."), **Plenty Connect** ("For households running their own Plenty Connect server. Live sharing, at home and away."). Note: "Night look, nudges and partner notes start on sensible settings. Change them any time in Settings." **Start using Little Joey** pinned. Choosing the second or third opens Plenty Core's pairing or join screen, then returns to Today.

### 5.5 Today (`07 Today`)
- **Top bar:** title **Today**; line under it "Bub · 3 weeks old" (the child's name and age); icons ⋮ and the cog. ⋮ holds: Night look on now / off now · Feeding light · Hand over to Sarah (Who's on) · Share today as a picture · Choose what's on Today.
- **Running timer card** (only while one runs): what it is and who started it ("Asleep in the cot · Sarah started it"), the time running (large), and one accent button: **Woke** for sleep, **Done** for anything else. A feed and a sleep can run at once (two cards). Tapping the card opens the timer's own screen.
- **Three big tiles** (each a 96 dp card): **Feed** ("Next side: Left", "2h 14m ago"), **Sleep** ("Awake for 1h 10m", "42m ago"), **Nappy** ("Last one wet", "1h 05m ago"). The three are the default; Settings › Trackers and buttons › Choose what's on Today can change them (up to four).
- **Totals line:** "Today: 7 feeds · 540 mL · 13h 20m sleep · 9 nappies" (only switched-on trackers).
- **Main action:** the accent **+**, which opens Log something else (5.10).
- With a **Pinned for tonight** note, it shows as one line under the bar ("Sarah: try the dummy after 2am").
- With **Home Assistant on Today** switched on: a line under the totals, "Nursery 22.5° · 55%".

### 5.6 Today with twins or siblings (`08 Today twins`)
Chips in the top bar replace the child line: **Bub · Sam · Both** (one per child, plus Both for twins or with "Log for both" on). Hold a chip to rename or reorder. **Both** shows both children's tiles, and a log from it goes to both (one `groupId`). No new exception to the Standard.

### 5.7 Feed quick panel (`09 Feed quick panel`)
Title **Feed**, ✕. "Tap a side and the timer starts". Two big buttons, **Left** ("Next side", in the accent) and **Right** ("Last time"). Then three: **Bottle**, **Pump**, **Solids** (only those switched on). Link: **Log a feed that already happened**. For a bottle-fed child (step 1's "Bottle"), the panel puts Bottle first and big, and the sides small. With "Feeding both" possible (twins), a fourth button **Both babies** opens 5.24.

### 5.8 Breastfeed timer (`10 Breastfeed timer`)
Sub-screen bar: back · **Breastfeed** · "Bub · started 3:02am" · ⋮ (Fix the times, Delete). Two circles: **Left** (running, accent ring, "Tap to pause") and **Right** ("Tap to switch"); tapping the other side switches. Line: "Last feed ended on the Right, so this one started Left". Card: **Total 19m 42s**, "Started 3:02am", link **Change times**. Chips: **+ Bottle top-up**, **+ Note**, **Burped**, **Position**. Bottom: **Pause** (outlined) and **Done** (accent). The same timer shows on the lock screen (5.36).

### 5.9 Bottle (`11 Bottle`)
Form, full screen, **Save** pinned. Bar: back · **Bottle** · "Bub · 3:14am · change". Chips: **Formula · Expressed · Mixed · Donor**. A stepper (−, "120 mL", +) and quick amounts **60 · 90 · 120 · 150** (from Settings). Rows: **Some left over** (switch; shows a stepper for what was left, and logs what Bub drank), **Formula made at** (time; drives the hour-old reminder), **Note**. Line: "A reminder at 4:05am says when the made-up bottle is an hour old." Expressed takes the oldest stash bag by itself (§8.6), with "From the stash: 120 mL, Sun 7am · change". Donor adds "Batch" (text). Pump uses the same form shape: Left mL, Right mL, or a timer.

### 5.10 Log something else (`13 Log something else`)
The **+** opens it. A 3-column grid of 88 dp buttons: **Bottle, Pump, Solids, Tummy time, Bath, Temperature, Medicine, Growth, Symptom, A first, Note, Your own** (and each of the person's own trackers). Only switched-on trackers show. "Only the trackers you use show here." Link: **Choose what goes on Today**. Each opens its short form (one Save pinned): Tummy time and Bath are timers; Temperature (tenths, "How it was taken": under the arm, ear, forehead, mouth, bottom); Medicine (name from the list you've used, "Given by", a note; **never a dose suggestion**: the person may type what they gave into the note); Growth (weight, length, head, any of them); Symptom (from a short list or typed, a note); A first (title, date, photo, note); Note; Your own (by its kind: a count, a timer, an amount or a note).

### 5.11 Nappy quick panel (`12 Nappy quick panel`)
Title **Nappy**, ✕. "Now · change the time. One tap saves it." Four big buttons: **Wet** ("most often", accent), **Dirty**, **Both**, **Dry**. One tap saves, closes the panel and shows "Wet nappy saved · Undo". Link **Add details: how wet, colour, rash, cream** opens the full form (How wet: A bit · Normal · Heavy; Colour with an ⓘ that links to official guidance on what's normal; Texture; Rash; Cream on; Note).

### 5.12 Today at 3am: night look (`14 Night look`)
The same Today in the night colours (§3). The running feed card grows: "Feeding · Left · Right had 11m", **08:42** large, three big buttons **Switch · Pause · Done**. Tiles for the rest. The Undo line ("Wet nappy saved · 3:10am · Undo") sits above the bar. The child line reads "Bub · Night look until 7am". Night look also turns on bigger buttons and a dimmer screen if those switches are on (5.30).

### 5.13 Timeline (`15 Timeline`)
Title **Timeline**; icons filter, sort, cog; search bar "Search entries, notes and people"; chips **Today · Yesterday · Sat 12 · Pick a day** (Pick a day opens Plenty Core's `DatePicker`). Under the bar: the **24-hour strip** (12am to 12am; sleep blocks in the chart palette's blue, feeds as apricot marks; with a key). Entries as cards under grey labels (This afternoon, This morning…): an icon, "Sleep · cot", detail ("Running · 42m"), the time and who logged it. Tap opens the entry to change it; long-press selects (✕ · "2 selected" · Delete · ⋮). Delete goes to the bin: "Moved to the bin · Undo". Main action **+**: add an entry for an earlier time. The search answers "When did they last…?" (searching "paracetamol" shows the last one first, with "3h 10m ago").

### 5.14 Trends (`16 Trends`)
Title **Trends**; icons Compare weeks, Save as a picture, cog; chips **7 days · 30 days · Since birth**. Card "Sleep a day" with "avg 13h 40m" and a bar chart. Number cards: Longest sleep ("25m more than last week"), Feeds a day ("About every 2h 50m"), Bottle a day ("Formula 420 · expressed 190"), Wet · dirty a day. Further down (scrolls): the **sleep pattern map** (a row per day, 12am to 12am), weight since birth, pumping per side, tummy time against the goal, and **"Usually feeds about now"** with the label "From your own records. Not advice." The note "These are your own numbers, not targets." Every chart reads out its values to a screen reader. Compare weeks shows this week beside last week.

### 5.15 More (`17 More`)
Title **More**; cog; search bar "Search Little Joey" (searches pages, entries and settings). Four hub cards in a 2 × 2 grid, each with one live line: **Family** ("Sarah is on tonight"), **Health** ("Vaccines Mon 12 Jan"), **Feeding** ("6 bags in the stash"), **Memories** ("First smile, Thu"). Then **Tools**: Last 24 hours · Report for the nurse or GP · How you're going · Routines and white noise · Feeding light · Babysitter mode · Teething and potty · Home Assistant. A hub or tool whose trackers are all switched off is hidden. While a child is on the way, a **Before baby** row comes first in Tools; after birth it becomes **Pregnancy records** (only if the logs were kept).

### 5.16 More › Family (`18 More Family`)
Sub-screen, back · **Family** · ⋮. Card: "Sarah is on tonight · Night shift until 3am, then you" with **Take over** (outlined) and **Need a hand?** (accent). Card: "While you were away · since 9am" with a one-line summary. Card: "Pinned for tonight · Sarah" with its text (tap to change; ⋮ › Pin a note for tonight). Label "Who looks after Bub": rows with each person and their level (**Can edit · View only · Log only**), "Daycare · Log only · A link that runs out Fri 19 Feb", then **Add someone** (opens Plenty Core's `ShareSheet` with the log-only level, or **Make a daycare link**: one child, log only, ends on a date you choose, shown as a QR code and a link). Further rows: **Night shifts** (5.23), **Key info card** (GP, allergies, emergency contacts; shown big in Babysitter mode), **Each of you** (each parent's sleep, own medicines and recovery reminders, postnatal check and leave dates).

### 5.17 More › Health (`19 More Health`)
Sub-screen with chips **Growth · Medicines · Vaccines · Visits**. Growth: latest weight ("4.12 kg · Wed · up 210 g"), a chart with the WHO band ("The shaded band is the WHO standard, to compare with. It isn't a target.", only if §15 Q3 allows), length and head the same; weight against birth weight in plain numbers; teeth chart; clothes and shoe sizes. Medicines: what was given, by whom, how long ago; reminders at times you set; "Log only, never doses". Vaccines: the National Immunisation Program schedule with ticks, batch numbers and reactions, reminders. Visits: checks and GP visits (added to Plenty Calendar when it's on the phone), newborn checks and hearing screen, questions for the nurse. "Coming up" list. Note: "Little Joey records and shows. It never gives doses or advice. Worried? Call Healthdirect on 1800 022 222." **Add a weight** (or the chip's own action) pinned. **Sick-day mode** in ⋮: temperatures, medicines and fluids on one screen.

### 5.18 More › Feeding (`20 More Feeding`)
Sub-screen with chips **Milk stash · Formula · Solids · Pumping**. Milk stash: number cards for the fridge and the freezer with the oldest date; "Use these first" rows with **Use** or **Thaw**; note "A bottle of expressed milk comes out of the stash by itself, oldest first. Use-by dates are the ones you choose in Settings."; **Add to the stash** pinned. Formula: tins (brand, opened, the use-by you enter from the label), nappies, wipes and cream on hand with the low-stock nudge. Solids: foods tried, first tastes, likes, reactions, allergen introduction with an ⓘ to ASCIA. Pumping: output per side over time, pump parts wash reminder.

### 5.19 More › Memories (`21 More Memories`)
Chips **All · Firsts · Monthly · Journal**. The weekly prompt card ("3 WEEKS OLD TODAY · Take this week's photo · Same spot each week makes a time-lapse." **Take the photo**). Firsts as rows (First smile, First bath, Came home, Hello, world). **Make a baby book** ("A PDF of your moments, ready to print"). On this day, the journal with a "this week" summary, first words, letters to your child, the weekly time-lapse, the **monthly photo card** (§6). Note: "Photos stay on this phone unless you share them with family." Main action: camera, "Add a moment". Voice notes open Plenty Voice Recorder; sharing a moment uses Plenty Gallery when it's on the phone, otherwise the share sheet.

### 5.20 Last 24 hours (`22 Last 24 hours`) (new)
Sub-screen, back · **Last 24 hours** · "Bub · 3 weeks old · since 3:12am yesterday" · Save as a picture. "Read this out if you call Healthdirect, the nurse or a GP." Big rows: **8 Feeds** ("Last at 2:10am, Left · 540 mL by bottle"), **6 · 2 Wet · dirty nappies** ("Last wet 1:40am"), **37.9° Highest temperature** ("1:00am, under the arm"), **11pm Paracetamol (infant)** ("Given by Sarah · logged only"), **13h Sleep** ("Longest 3h 20m"). Pinned: **Call Healthdirect · 1800 022 222** (opens the dialer, never calls by itself) and **Send as a picture**. Only switched-on trackers. Records only, no advice.

### 5.21 Today while Bub's on the way (`05 Today on the way`)
Title **Today**, line "Bub · due 1 March 2027". A big accent card **Bub's here! · Tap when they're born**. Card "11 weeks to go · 29 weeks along". Two tiles: **Contractions** ("Tap to time one"; the timer shows length, how far apart, how many this hour, and **Send to the hospital** as text through the share sheet) and **Kicks** ("10 in 38m today"). Rows: **Hospital bag** ("14 of 22 packed · Plenty To Do"), **Appointments**, **Names shortlist** ("Shared with Sarah"), **Birth plan and hospital** (notes, the hospital's number). Edit details is in ⋮. Timeline and Trends show the pregnancy logs; More shows Before baby.

### 5.22 Bub's here! (`06 Bubs here`)
Form: back · **Welcome to the world!** "We've filled in what we know. Change anything." Rows: Name ("Not sure yet? Change it any time in Settings › Little Joey › Children"), Born, Time, Weight, Length, Head. Switches: **Keep the contraction and kick logs**, **Move appointments to Health**, **Keep the names shortlist** (all on). **Start tracking Bub** pinned. After it Today becomes 5.5, and a first "Hello, world" moment is made.

### 5.23 Night shifts (`23 Night shifts`) (new)
More › Family › Night shifts. "Who's on, and when. Family notes, nudges and Need a hand? go to whoever is on; the other phone stays quiet." Rows per parent with their hours ("Declan · 7:00 pm – 3:00 am", "Sarah · 3:00 am – 7:00 am"); **Days** (Every night, or chosen days with `DayCircles`); **Swap tonight**; **Remind me when my shift starts** (switch). Card "Last night: Declan slept 4h 10m · Sarah slept 5h 25m" (from each parent's own sleep, if they log it). **Save** pinned.

### 5.24 Feeding both (`24 Tandem feed`) (new)
For twins: back · **Feeding both** · "Started 3:02am" · ⋮. One card per baby: name, "Next time: Right", a side circle with its own time, **Pause** and **Done**. "Each baby keeps their own side and time. Done on one leaves the other running." **Both done** pinned. Both entries share a `groupId`.

### 5.25 Already logged (`25 Already logged`) (new)
Plenty Core `Dialog` when someone logs the same kind for the same child within 5 minutes of another person's entry: **Already logged** · "Sarah logged a wet nappy for Bub 2 minutes ago. Is this the same one?" · **Keep both** (outlined) · **Use Sarah's** (main; drops this one, no bin entry). Only between different people; your own double taps are handled by Undo.

### 5.26 Feeding light (`26 Feeding light`) (new)
Full screen with no bars: a warm amber glow on black, ✕ top right, "Feeding light · Tap anywhere to turn it off", and a **Brightness** slider (`PlentySlider`). Keeps the screen on while open; uses the shell's brightness and keep-on.

### 5.27 Settings (`27 Settings`)
Plenty Core's Settings, in the fixed order (§7.1). Header card: the logo on an app-colour tile, **Little Joey**, "Feeds, sleeps, nappies and how Little Joey syncs".

### 5.28 to 5.35 Settings pages
`28 Settings Children`, `29 Settings Trackers and buttons`, `30 Settings Night look`, `31 Settings Plenty Connect`, `32 Settings Notifications`, `33 Settings Make it yours`, `34 Settings Privacy and security`, `35 Settings Your data`: every row is in §7.

### 5.36 Lock screen, widgets and tiles (`36 Lock screen widgets and tiles`)
- **Running timer notification** (lock screen, no unlock needed): "Feeding · Left · 08:42", "Right had 11m · Sarah started it", buttons **Switch side · Pause · Done** (sleep: **Pause · Woke**; pump: **Pause · Done**). The time counts up in the notification itself.
- **Partner note:** "Sarah logged a wet nappy" with "Bub · 3:10am".
- **Need a hand?:** "Sarah needs a hand" with **I'm coming** (tells her phone).
- **Widgets:** small (BUB · Fed 2h 14m · Asleep 42m · Next side: Left; tap a line to log) and wide (four one-tap buttons of your choice: Feed, Sleep, Nappy, Pump).
- **Quick Settings tiles (four):** Feed ("Running · 08:42" or "Tap to start"), Nappy ("Tap to log wet"), Sleep, Night look.
- **App shortcuts:** Start a feed, Nappy, Sleep.
- **NFC sticker:** a tap on a sticker you've set (Settings › Trackers and buttons › NFC stickers) logs what it's set to (start a bottle, log a wet nappy). See §15 Q1.
- **Home Assistant buttons:** a Zigbee button by the change table logs a nappy (a second press within 10 seconds makes it dirty), through Plenty Connect.
- Nothing here shows more than the child's name and the entry; **no health details on the lock screen** beyond what's listed.

## 6. New in this release

Everything is new (new app). The eleven features added on 14 December 2026, all approved, all able to be switched off:

1. **Need a hand?** One tap (Family, the lock screen, the Need a hand tile in ⋮) sends "Declan needs a hand" to the other parent's phone(s), and to whoever is on with night shifts set. It comes through quiet hours. The answer **I'm coming** shows on the asker's phone. Through the live channel; without one, it's sent with the next sync (5 s after the tap) and the asker sees "Sent. It reaches Sarah when her phone next syncs."
2. **Last 24 hours** (5.20).
3. **Night shifts** (5.23).
4. **Corrected age** for babies born early: Settings › Children › Corrected age (off); then the child's gestation at birth is asked once, both ages show ("3 weeks old · corrected: due in 2 weeks" / "8 weeks old · 4 weeks corrected"), and Trends and growth can use corrected age. Shown until 2 years corrected, then only the real age.
5. **Feeding light** (5.26).
6. **Tandem feeds for twins** (5.24).
7. **Nappies running low → Plenty To Do:** the low-stock nudge for nappies, wipes, cream or formula offers **Add to the shopping list**, through the family door to Plenty To Do's shopping list when it's on the phone (otherwise the button isn't shown).
8. **Share today as a picture:** ⋮ on Today makes one tidy picture of today's summary (name, age, feeds, sleep, nappies, a moment if chosen) and opens the share sheet. Nothing is uploaded.
9. **Monthly photo card:** the monthly photo prompt saves a new copy with "1 month old" and the date written on it (the original is kept), ready to share.
10. **Keep the screen on during a feed:** Settings › Night look (off by default).
11. **Already logged → Keep both or Use Sarah's** (5.25).

## 7. Settings

### 7.1 The main page

1. **Plenty Connect** · **Other ways to sync**
2. **Your data** · **Backups** · **Recycle bin**
3. Label **Little Joey**: **Children** · **Trackers and buttons** · **Night look**
4. **Notifications**
5. **Permissions**
6. Label **Look and feel**: **Make it yours** · **Accessibility** · **Language and region** · **Format**
7. **Privacy and security**
8. (No Advanced.)
9. Label **Help and About**: **Help** · **Send feedback** · **About** · **Plenty Software**

No words under main-page rows; every row has its accent icon (Children: a baby face; Trackers and buttons: a tick; Night look: the moon), and ›.

Keys below are under Little Joey's settings file, registered with Plenty Core's settings rules (copied to Plenty Connect's `settings` collection when joined). **P** = phone-only (never travels).

### 7.2 Children (`28 Settings Children`)
Header: "Children · Who you're looking after, and who helps".

| Row | Values · default | Key |
|---|---|---|
| Each child (Bub, Sam…) | opens the child's page | records, not settings |
| Add a child | opens the step 1 form | — |
| Add one that's on the way | opens the on-the-way form | — |
| Show age as | Weeks, then months (default) · Days, then weeks, then months · Months only | `children.ageFormat` |
| Corrected age | off | `children.correctedAge` |
| Log for both (twins) | on | `children.logForBoth` |

**A child's page:** Name or nickname · Born or Due · Time · Birth weight, length, head · Weeks along at birth (only with corrected age) · Photo (stays on this phone unless "Share the photo" is on) · Colour (used for the child's chip and Timeline marks) · How they're fed (Breast · Bottle · Both) · **For the growth chart** (Boy · Girl · Leave it out: the WHO charts differ by sex; "Leave it out" shows no band) · **Who looks after them** (Plenty Core `ShareSheet`: private, household, chosen people; each Can edit · View only · Log only) · **Delete child** in red (to the bin with every entry; "Moved to the bin · Undo").

### 7.3 Trackers and buttons (`29 Settings Trackers and buttons`)
Header: "Trackers and buttons · Use only what you need. Off hides it everywhere; nothing is deleted."

| Row | Values · default | Key |
|---|---|---|
| **Feeding and sleep** | | |
| Breastfeeding | on | `trackers.breast` |
| Bottles | on | `trackers.bottle` |
| Pumping and milk stash | on | `trackers.pump` |
| Solids and allergens | off | `trackers.solids` |
| Sleep and awake time | on | `trackers.sleep` |
| **Care and health** | | |
| Nappies | on | `trackers.nappy` |
| Cloth nappies | off (wash days, stash count) | `trackers.cloth` |
| Tummy time, bath and play | on | `trackers.play` |
| Medicines and temperature | on | `trackers.meds` |
| Growth and vaccines | on | `trackers.growth` |
| Teething and potty | off | `trackers.teething` |
| **Extras** | | |
| Moments and journal | on | `trackers.moments` |
| Before baby | on (shows only while a child is on the way) | `trackers.beforeBaby` |
| For the parents | on (night shifts, each parent's sleep, recovery reminders, how you're going) | `trackers.parents` |
| Home Assistant on Today | off | `trackers.homeAssistant` |
| **Buttons** | | |
| Choose what's on Today | Feed, Sleep, Nappy (up to four, in order) | `today.tiles` |
| Hand | Right (default) · Left: puts the main buttons and + on that side | `today.hand` |
| Gentle vibration | on | `buttons.vibrate` |
| Quick bottle amounts | 60, 90, 120, 150 mL | `bottle.quickAmounts` |
| Default bottle | 120 mL, Formula | `bottle.default` |
| Milk use-by | Fridge 4 days · Freezer 3 months (the person sets these from the guidance they follow) | `stash.useBy` |
| NFC stickers | opens the sticker list (each: what it logs) | **P** `nfc.stickers` |
| Your own trackers | opens the list (name, icon, kind, unit, goal) | records (`tracker`) |

### 7.4 Night look (`30 Settings Night look`)
Header: "Night look · Warm amber on black, with no white or blue light".

| Row | Values · default | Key |
|---|---|---|
| Night look | **When it gets dark** (default) · By time only · Always · Off | `night.mode` |
| From | 7:00 pm | `night.from` |
| Until | 7:00 am | `night.until` |
| Also when the phone goes dark | on ("If the phone's dark mode comes on in the evening before 7pm, night look comes on then") | `night.followPhone` |
| Dimmer screen while it's on | on | `night.dim` |
| Bigger buttons at night | on | `night.bigButtons` |
| Keep the screen on during a feed | off | `night.keepOn` |

A preview card shows the night colours. Note: "Night look: When it gets dark · By time only · Always · Off. By day Little Joey uses your theme (True black unless you change it). Turn night look on or off now from ⋮ on Today or the Night look tile." Each person's settings are their own (they travel with the settings copy, so a new phone keeps them).

### 7.5 Plenty Connect (`31 Settings Plenty Connect`)
Plenty Core's page. Joined: status card ("Connected · Plenty Family · as Declan · This phone: Pixel 9a · Last sync: 12 seconds ago · live"), **Sync now**, **Sync in the background** ("Live, and every 15 min" when the server has `live`; otherwise every 15 minutes by default: 30 min, 1, 6, 12 or 24 h), **Local (at home)**, **Public (away from home)**.

| What this app sends | Default | Key |
|---|---|---|
| Children and entries | on | `send.entries` |
| Running timers ("So either of you can stop one") | on | `send.timers` |
| Moment photos ("Only ones you share with family") | on | `send.photos` |
| Settings | on | `send.settings` |

**Stays on this phone** card: "Stays on this phone, never sent: App lock, widgets and tiles, NFC stickers, the backup folder and this phone's name." (A test checks it against the phone-only list.) Then **Disconnect this app** and **Leave the server** in red, each behind its dialog. Not joined: the join note, Scan the QR code, Paste a join link, and Use Plenty Connect? when another app here is joined. A server without `littlejoey`: "Your Plenty Connect server needs an update".

### 7.6 Other ways to sync
Plenty Core's page: **Sync with another device** (QR pairing, 6-digit check, same Wi-Fi, files travel too) and **Sync through a folder**. Honours What this app sends.

### 7.7 Your data (`35 Settings Your data`)
Header: "Your data · Everything Little Joey keeps is yours".

| Row | What it does |
|---|---|
| Choose what to export | Tick boxes: Children and entries · Milk stash and formula · Moments (with photos) · Your own trackers · Settings · Plenty Connect details; Kind of file: Little Joey backup (default), CSV, Baby Buddy |
| Choose what to import | The same ticks; Little Joey files, CSV, Baby Buddy |
| Transfer between devices | Plenty Core's |
| **Other apps and files** | |
| Report for the nurse or GP | PDF: pick the child and the dates (default the last 7 days); the layout from the 9 December designs (numbers, day by day, growth, medicines given, questions for the nurse, "These are the family's own records. They are not medical advice.") |
| Export as CSV | One file per kind, through Plenty Core's CSV (formula guard on) |
| Export for Baby Buddy | Baby Buddy's import format (§9.6) |
| Bring in from another tracker | Baby Buddy, CSV (with a column picker), and any tracker formats the research finds (§9.6) |
| **On this phone** | |
| What's stored | "214 entries · 38 MB" |
| Reset all settings | red, behind a dialog; never touches children or entries |

### 7.8 Backups and Recycle bin
Plenty Core's pages, with the Standard's defaults (once a day, keep 7; files `plenty-littlejoey-YYYY-MM-DD-HHmm.<ext>`; photos included). The bin keeps everything 30 days; a child comes back whole with its entries.

### 7.9 Notifications (`32 Settings Notifications`)
Header: "Notifications · What Little Joey tells you, and when". Each person's choices are their own.

| Row | Values · default | Key |
|---|---|---|
| **While something runs** | | |
| Running timers | **Always on** (ⓘ "Android needs a notification while a timer runs. It's how Switch, Pause and Done work on the lock screen.") | channel `timers` |
| **From your family** | | |
| When someone logs something | on | `notify.partnerLogs` (channel `family`) |
| Need a hand? | on | `notify.help` (channel `help`, high importance) |
| Who's on handover | on | `notify.handover` |
| Only when I'm on | on ("With night shifts set, family notes go to whoever is on") | `notify.onlyWhenOn` |
| **Reminders** | | |
| Feed-gap nudge | Off · a gap you choose (1h 30m to 6h, in 15 min steps) | `notify.feedGap` (channel `nudges`) |
| Formula bottle an hour old | on | `notify.formulaHour` |
| Medicines | on ("At the times you set") | `notify.medicines` (channel `reminders`) |
| Vaccines and appointments | 1 day before · Off · On the day · 2 days before · 1 week before | `notify.appointments` |
| Milk use-by | on | `notify.stashUseBy` |
| Pump parts wash | off (after each pump, or a time you set) | `notify.pumpParts` |
| Tummy time goal | off | `notify.tummy` |
| Water while breastfeeding | off | `notify.water` |
| How you're going | off (a gentle weekly check-in with links to PANDA and Beyond Blue) | `notify.checkIn` |
| Low stock (nappies, wipes, cream, formula) | on | `notify.lowStock` |
| Night shift starting | on | `notify.shiftStart` |
| **Quiet** | | |
| Quiet hours | Off · from and until ("Nudges wait; Need a hand? still comes through") | `notify.quiet` |
| Android's notification settings | last row | — |

### 7.10 Permissions
Plenty Core's page, in groups. **So timers and reminders work:** Notifications, Exact alarms, Run in the background (foreground service for timers and white noise). **For the extras:** Camera (QR pairing, photos), NFC (stickers). Never asks for: location, contacts, microphone (voice notes go to Plenty Voice Recorder), phone calls (the Healthdirect button opens the dialer).

### 7.11 Make it yours (`33 Settings Make it yours`)
| Row | Values · default | Key |
|---|---|---|
| **Widgets** | | |
| Add the Today widget | — | — |
| Add the Log buttons widget | — | — |
| Add the Quick Settings tiles | 4 | — |
| Widget style | Match the app · Light · Dark | **P** `widget.style` |
| (line) "Hold the Little Joey icon for Start a feed, Nappy and Sleep." | | |
| Theme | True black (default) · Dark · Light | Plenty Core's |
| **Colour ideas** (Little Joey's own) | Terracotta (default) · Eucalyptus · Dusk; choosing one sets App colour and Accent | `colours.idea` |
| App colour · Accent | the colour wheel | Plenty Core's |
| Same colours in every Plenty app | off | Plenty Core's |
| Style · Corners · Spacing | Plenty Core's | Plenty Core's |
| Names under the tabs | on | Plenty Core's |

### 7.12 Privacy and security (`34 Settings Privacy and security`)
| Row | Values · default | Key |
|---|---|---|
| App lock | Off · PIN, pattern or fingerprint | **P** Plenty Core's (protected) |
| Hide from screenshots | on | Plenty Core's (protected) |
| **Going online** | | |
| Your Plenty Connect server | on (only when joined) | — |
| Home Assistant, through Plenty Connect | off ("Only what an admin ticked") | `online.homeAssistant` |
| (note) "Little Joey doesn't go online by itself. Links like Healthdirect, Red Nose and PANDA open in your browser." | | |
| What leaves this phone | page | — |
| Our promise | page | — |

### 7.13 Accessibility, Language and region, Format, Help, Send feedback, About
Plenty Core's pages. Format gives mL, kg, cm and °C (and the 12 or 24-hour clock); Little Joey keeps no unit settings of its own. About credits every crate and "ideas from" Huckleberry, Baby Daybook, Baby Buddy, Sprout, Talli, Nara and BabyTime (ideas only, no code).

## 8. Rules the engine must keep

### 8.1 The safety rule
Little Joey records and shows. It never gives medical advice, never suggests or works out doses, and never says an amount or a time is right or wrong. The feed-gap nudge only uses a gap the parents choose. "Usually feeds about now" is labelled "From your own records. Not advice." Growth bands say "It isn't a target." Where advice matters, an ⓘ links to an official Australian source (Healthdirect 1800 022 222, Red Nose, ASCIA, PANDA, Beyond Blue, Queensland child health services); research the exact pages and keep them in one list in the app. Every PDF says "These are the family's own records. They are not medical advice."

### 8.2 Timers
- A timer keeps its start time and its paused spans, never a running count: the time shown is `now − start − paused`, so it survives the app closing, a restart and a phone that slept.
- One feed timer and one sleep timer can run at once per child (dream feeds); a pump timer per person; twins can have a feed timer each.
- **Switch** closes the current side's segment and opens the other's. The **next side** is the side the last breastfeed ended on, swapped; "Next side: Left" on Today.
- Either parent can pause, switch or stop a shared timer; the last change wins; the notification on every phone updates.
- A timer left running over 4 hours (feed) or 16 hours (sleep) shows "Still running? Started 3:02am" with **Stop at…**, never stops by itself.
- Sleep is **nap** or **night** by the time it started (night from the `night.from` time to 5am by default; the person can change it on the entry).
- **Awake for** counts from the end of the last sleep.

### 8.3 Days and totals
Days run midnight to midnight in the phone's time zone. An entry that crosses midnight counts in the day it started; sleep totals split at midnight on Trends. Totals count only switched-on trackers. "Feeds a day" counts breastfeeds and bottles; a top-up after a breastfeed is part of that feed. Volumes in whole mL, weights in grams, lengths in millimetres, temperatures in tenths of a degree (shown through Format).

### 8.4 Night look
- `When it gets dark` (default): on from `night.from` (7pm) until `night.until` (7am). With `night.followPhone` on, if the phone's own dark mode switches on between midday and `night.from`, night look comes on then. It goes off at `night.until` even if the phone is still dark. A phone kept in dark mode all day doesn't get night look by day: Little Joey uses its normal theme (true black by default) and night look from 7pm.
- `By time only`: from and until, ignoring the phone. `Always` and `Off` as named.
- The manual switch (⋮, the tile) holds until the next change point.
- Night look is Little Joey's own colours laid over Plenty Core's Theme through the theme layer (§12.1); it never changes the person's chosen theme.

### 8.5 Sharing and who logged it
Every entry carries who logged it (person id and name) and the device. A child's entries, timers and moments follow the child's share (§9.4). Log only means they can add entries and see Today for that child, not change or delete others' entries, nor see Health, Memories or Trends. A daycare link is log only, for one child, ending on its date; entries from it are marked "Daycare".

### 8.6 Milk stash
Expressed bottles take from the oldest bag that's still in date (fridge before freezer); a thawed bag moves to the fridge with a 24-hour use-by unless the person sets another. Use-by days come from `stash.useBy`, set by the person. The use-by reminder fires the morning of the day.

### 8.7 Reminders and nudges
Feed-gap nudge: when the time since the last feed started passes the chosen gap, once, to whoever is on (or both). Formula hour-old: an hour after "Formula made at". Medicine reminders: at the times set for that medicine, never worked out. Quiet hours hold nudges until they end; Need a hand? and running timers ignore quiet hours. Exact alarms through the shell; set again after a restart, an update or a time change.

### 8.8 Corrected age
Corrected age = real age − (40 weeks − weeks along at birth). Only shown with `children.correctedAge` on and weeks along under 37; shown until 2 years corrected.

### 8.9 Already logged
Same child, same kind (feed, nappy, bottle, medicine), a different person, within 5 minutes: the dialog (5.25). Medicine always asks, at any gap under 4 hours: "Sarah logged Paracetamol (infant) for Bub at 11pm" (a record of what's there, not advice).

### 8.10 Undo, the bin and editing
Every save shows "Saved · Undo" (or "Wet nappy saved · Undo") for 8 seconds (longer with Accessibility's longer messages). Deleting goes to the bin with Undo. An entry can always be changed afterwards (times, side, amounts, who logged it stays).

## 9. Data

### 9.1 What today's app keeps
None: new app. Nothing to take over.

### 9.2 On the phone
`plenty-store` (one SQLite file), records with revs, the bin and phone-only flags; photos by hash (`plenty-store` files); big files streamed. Unknown fields kept.

### 9.3 The collection and record kinds
One collection, **`littlejoey`** (not private-only), with a `kind` in each record's data. Ids start with the device prefix; child ids are stable across devices. `null` clears a field; a missing field is left alone.

| kind | Fields (all optional unless marked) |
|---|---|
| `child` | **name**, status (`born` · `onTheWay`), born (date-time with zone), due (date), weeksAtBirth, birthWeightG, birthLengthMm, birthHeadMm, chartSex (`boy` · `girl` · null), fed (`breast` · `bottle` · `both`), colour, photoHash (only when shared), order |
| `entry` | **childId**, **type**, **start**, end, by (personId), byName, device, groupId, note, photoHashes, and by type: `breast` (segments [{side, start, end}], topUpMl), `bottle` (milk `formula`·`expressed`·`mixed`·`donor`, ml, leftOverMl, madeAt, stashId, batch), `pump` (leftMl, rightMl), `solids` (foods, reaction, liked), `sleep` (where, settle, kind `nap`·`night`, pauses), `nappy` (wet `none`·`bit`·`normal`·`heavy`, dirty, colour, texture, rash, cream), `tummy`, `bath`, `play` (what), `temperature` (tenthsC, method), `medicine` (name, given (free text), by), `growth` (weightG, lengthMm, headMm), `symptom` (what), `vaccine` (name, batch, reaction), `visit` (what, where), `first`, `moment`, `journal`, `question`, `contraction`, `kick` (count), `custom` (trackerId, value), `teeth` (tooth), `potty`, `parentSleep`, `parentMed` |
| `timer` | **childId**, **type** (`breast`·`sleep`·`pump`·`tummy`·`bath`·`contraction`·`custom`), **startedAt**, pausedAt, pausedMs, segments, side, startedBy, groupId |
| `stash` | ml, place (`fridge`·`freezer`), pumpedAt, useBy, label, thawedAt, usedAt, entryId |
| `stock` | what (`formula`·`nappies`·`wipes`·`cream`), brand, size, count, openedAt, useBy, lowAt |
| `tracker` | name, icon, kind (`count`·`timer`·`amount`·`note`), unit, goal |
| `reminder` | childId, kind (`medicine`·`vitamin`·`custom`), name, times, days, on |
| `nightplan` | childIds, shifts [{personId, from, until}], days, swap (date) |
| `pin` | childId, text, until |
| `nudge` | from, to (personIds), at, answeredBy, answeredAt (Need a hand?) |
| `checklist` | name (`hospitalBag`·`bedtime`·custom), items [{text, done}] (used only when Plenty To Do isn't on the phone) |
| `appointment` | childId, what, at, where, calendarEventId (only when Plenty Calendar isn't on the phone, or as the link to its event) |
| `name` | text, likedBy (personIds), notes (the names shortlist) |
| `info` | childId, gp, allergies, contacts, notes (the key info card) |

### 9.4 What syncs, and sharing
- **Syncs** (when What this app sends allows): every kind above; photos only when the person shares them (by hash through Plenty Core's file sync; over 8 MB streams).
- **Never sent:** App lock, the backup folder, NFC stickers, widget style, this phone's name, passwords and keys.
- **Sharing:** each child has a share (private, household or chosen people; can edit, view only or **log only**). Records with a `childId` follow that child's share (the "things inside things" rule). Records without one (`stash`, `stock`, `tracker`, `nightplan`, `nudge`, `checklist`, `name`) are shared with everyone who looks after any of the person's children, at can edit.
- **Settings:** registered with Plenty Core's settings rules; the copy goes to `settings` as `littlejoey-<personId>`; the keys marked **P** in §7 are phone-only.

### 9.5 Without a server
Just this phone: everything works. Sync with another device and folder sync carry the same records and files. "Within moments" needs Plenty Connect with `live`; otherwise a sync 5 seconds after each change and a pull when the app comes to the front.

### 9.6 Import and export
- **Little Joey backup and Transfer:** Plenty Core's formats.
- **CSV:** one file per kind, with headers in plain words (Australian dates and the chosen units in a second header row; raw values in the data).
- **Baby Buddy:** research its import and export formats (Baby Buddy is BSD-2-Clause; ideas and formats only, no code) and map feeds, sleep, nappies ("changes"), tummy time, temperature, weight, height, head, notes, pumping both ways. Old Baby Buddy files import; Little Joey's Baby Buddy export imports back into Baby Buddy.
- **Other trackers:** research which of Baby Daybook, Huckleberry, Glow Baby, Nara, Sprout and BabyTime export, and in what format; import the ones that are files a person can get.
- **PDFs:** the nurse or GP report, the baby book, Last 24 hours as a picture.
- Imports check every value (known keys, sane ranges, sizes), never crash, only add what isn't there, and say what they did ("Added 412 entries for Bub").

## 10. Inventory (the definition of done)

**Screens:** first open; Use Plenty Connect?; Step 1 of 2; Step 2 of 2; Today; Today with twins; Today on the way; Bub's here!; Feed, Nappy and Log something else quick panels; Breastfeed timer; Bottle; Pump; Solids; Tummy time; Bath and play; Temperature; Medicine; Growth; Symptom; A first; Note; Your own tracker; Nappy details; Night look on every screen; Timeline (search, filter, sort, day chips, 24-hour strip, edit, select); Trends (three ranges, compare weeks, sleep pattern map, save as a picture); More; Family (who's on, while you were away, pinned note, who looks after, add someone, daycare link, key info card, each of you); Night shifts; Health (Growth, Medicines, Vaccines, Visits, sick-day mode, teeth, sizes); Feeding (stash, formula and stock, solids and allergens, pumping); Memories (firsts, monthly, journal, time-lapse, baby book, monthly photo card, first words, letters); Last 24 hours; Report for the nurse or GP; How you're going; Routines and white noise (bedtime checklist, what helped them settle, white noise played offline with a stop timer); Feeding light; Babysitter mode (big buttons, the key info card, nothing else; leaving it needs App lock or a hold); Teething and potty; Home Assistant; Before baby (contraction timer with send, kick counter, hospital bag, appointments, names, birth plan); Feeding both; Already logged; Settings and every page in §7.

**Features:** every feature of the 9 December list of 138 (in the 9 December designs' "Every feature" page, all now first release), the eleven in §6, the toddler years (potty, toddler meals and new foods, words and sentences, a daily routine chart for daycare: shown as the child grows, from 12 months), and the Plenty family links (Calendar, To Do, Clock night-feed alarms, Recipes baby food, Gallery and Voice Recorder), each a button that appears only when that app is on the phone.

**Permissions:** notifications, exact alarms, foreground service (timers, white noise), camera, NFC.

**Notifications (channels):** `timers` (always on), `family`, `help`, `nudges`, `reminders`, `appointments`, `stash`, `stock`, `shifts`, `checkin`.

**Widgets and shortcuts:** small widget, wide widget, four Quick Settings tiles (Feed, Nappy, Sleep, Night look), three app shortcuts, NFC stickers, Home Assistant buttons (through Plenty Connect).

**Formats:** Little Joey backup, Transfer, CSV, Baby Buddy (both ways), other trackers' files (import), the nurse or GP PDF, the baby book PDF, pictures (share today, Last 24 hours, charts, monthly card).

## 11. Crates (and the shell)

| Job | Crate or piece | Licence | Notes |
|---|---|---|---|
| Dates, times, zones | `jiff` | MIT/Unlicense | Pure Rust; the family's choice |
| Records | `serde`, `serde_json` | MIT/Apache-2.0 | Unknown fields kept |
| Storage | `plenty-store` (`rusqlite`, bundled SQLite) | MIT | Plenty Core |
| Screens | `plenty-ui` (Slint behind it) | GPL-3.0 (Slint's) | Never Slint directly |
| CSV | `csv` through Plenty Core | MIT/Unlicense | Formula guard on export |
| PDFs | Plenty Core's `pdf` piece (`krilla` unless testing picks another) | MIT/Apache-2.0 | Report, baby book |
| Pictures | Plenty Core's `photo` piece (`image`, `kamadak-exif`, `little_exif`) | MIT/Apache-2.0, BSD-2 | Strip the place from photos; monthly card text |
| Zip | `zip` | MIT | Baby book and exports |
| QR codes | Plenty Core's | — | Pairing, daycare link |
| White noise | Generated in Rust (white, pink, brown, a shush and a heartbeat made from noise shaping), played through AAudio | — | No sound files needed; nothing online |
| Growth data | WHO Child Growth Standards tables (0–5 years), if the licence allows (§15 Q3) | to check | WHO's own `anthro` R package is GPL-3 |
| NIP schedule | A table in the app, from the Australian Government's National Immunisation Program schedule (health.gov.au) | public information | Updated with app releases; "Check with your GP or the NIP schedule" link |

**Shell (all already in Plenty Core's allowed list, §4.3):** notifications with buttons that reach Rust; foreground service for running timers and playing white noise; exact alarms set again after restarts; widget providers and the Quick Settings tile; app shortcuts; the camera for QR codes and photos; brightness and keep-on (feeding light, keep the screen on); picked folders and the share sheet; the dialer (an `ACTION_DIAL` intent through the share/intent door); the family doors to Plenty To Do and Plenty Calendar. **NFC** is the one question (§15 Q1).

## 12. For Plenty Core and Plenty Connect

### 12.1 Plenty Core pieces (built first, with tests, as a new Plenty Core version; Standard §4.5)
1. **Running timer notification:** a count-up timer kept as start and paused spans, shown in an ongoing notification with up to three buttons that reach Rust (Switch side, Pause, Done / Woke), updated from another device's change, surviving the app closing and a restart. Builds on Clock's timer and stopwatch pieces in 0.12.0. Shared with Plenty Clock, Plenty Recipes (cooking timers) and Plenty Health (fasting, workouts).
2. **The live channel's client:** keeps a connection to Plenty Connect's `live` while the app is open or a timer runs, and on "changed" pulls at once; falls back to sync-soon and pull-on-open. Shared with Plenty Find.
3. **A theme layer:** lets an app lay its own colours over `Theme` at runtime (for night look), with the text-contrast rules still applied. Little Joey's night look colours stay in Little Joey.
4. **App's own colour presets in Make it yours:** a hook so an app can add its own row (Little Joey's Colour ideas) to Plenty Core's Make it yours page, in the place §8.10 gives "the app's own colours".
5. **Share as a picture:** draw a card or chart (a `plenty-ui` view) to a PNG and open the share sheet. Shared with Trends-like screens in Budget, Weather, Health.
6. **Charts:** bar, line with a shaded band, and a day-by-hour strip, all reading out their values (check what Budget and Weather already added; add only what's missing).
7. **Quick panel with big choice buttons:** check `BigChoices` in the quick panel covers 5.7, 5.10 and 5.11 (two big buttons, a 2 × 2 grid and a 3-column grid); add a grid size if it doesn't.
8. **The `pdf` piece**, if it isn't in Plenty Core yet (shared with Plants and Notes).
9. **NFC tag read** in the shell, only if Declan says yes (§15 Q1).

### 12.2 Plenty Connect (one update, with black-box tests; Standard §9.7)
1. `littlejoey` in the collection list (`server/src/store.rs`), label "Little Joey", kinds as §9.3; an app entry in `server/src/apps.rs` (key `littlejoey`, name "Little Joey", app id `org.plentysoftware.littlejoey`).
2. **Sharing per child:** a record with `childId` follows the child record's share, as a to-do follows its list (`server/src/records.rs`). Records without a child are shared with the union of people who look after the owner's children.
3. **Log only:** a new share level: can add records under that child and read that child's `child` record and its last 24 hours of entries; can't change or delete others' records. Old apps never see the level (it's only on `littlejoey` children).
4. **Daycare link:** an admin or parent makes a link for one child, log only, ending on a date; the server's web page shows a simple log form (Feed, Sleep, Nappy, Note) and today's list for that child, no account needed; entries marked "Daycare"; the link can be ended any time.
5. **`live` in `hello.features`:** a long-lived connection (WebSocket or server-sent events, whichever the server already suits) that tells a device "something changed in collection X" for records it can see, and relays `nudge` records at once. Shared with Plenty Find's live view.
6. **The web page:** a Today view per child (running timers, since-last times, today's totals) and a CSV download per child, for people who look after that child.
7. **Recently deleted and downloads** match the 30-day bin for the new kinds.
8. **Home Assistant** (only what an admin ticked): sensors per child (last feed, next side, asleep or awake, last nappy), and the nursery temperature and humidity read back for Today; buttons from Home Assistant that log an entry (`plenty_littlejoey_log` with child and type). Events are `plenty_*` only; the token never leaves the server.

### 12.3 Listings and the Standard
- Little Joey's own F-Droid repo (like Restock's), set up by the Plenty Connect session.
- At 0.1.0: plentysoftware.org/little-joey/ switches from "coming soon" to the F-Droid button; the Download page strip too; an `apps.py` entry for the README's "Part of Plenty Apps" row; the privacy policy says what Little Joey sends.
- The Standard's §3 row for Little Joey: bars **Today / Timeline / Trends / More**, collection `littlejoey`, Backups yes.

## 13. Order of work

1. **Copy** this handover into `docs/handovers/` and the pictures into `docs/designs/`; commit.
2. **Outline** for Declan (§1); wait for go.
3. **Research** (a day at most, in the outline): Baby Buddy's formats; other trackers' exports; the WHO data licence; the NIP schedule source; the official links for every ⓘ; Android limits on foreground services and lock-screen notifications from Android 8 to 15 (and 16 if out).
4. **Plenty Core** pieces in §12.1, after Clock's 0.12.0 is out; released as a new Plenty Core version.
5. **Plenty Connect** update in §12.2, released before Little Joey 0.1.0; Declan updates his server from exact steps.
6. **The app**, in this order so a usable build exists early for Declan's own testing: first open and the steps; Today with the three tiles, the timers and their notification; Feed, Nappy and the +; Timeline; sync (all three ways) and the live channel; Settings; then Trends; More and its pages; Before baby and Bub's here!; the eleven new features; widgets, tiles, shortcuts, NFC; import, export and PDFs.
7. **Checks** (§14), then release **0.1.0 (beta)** with every feature, as soon as everything is green. Aim: in testing by mid-January 2027.

## 14. Checks

- **Unit tests:** timer maths (pauses, switching, two devices changing one timer, across midnight, a time-zone change); next side; nap or night; day totals and the midnight split; corrected age; stash order and use-by; night look's rule (every case in §8.4); the feed-gap nudge and quiet hours; Already logged; units and Format; CSV and Baby Buddy both ways; imports with bad files; the safety rule (no screen shows a dose; a test greps the words list for "dose" outside the ⓘ texts).
- **The screens check:** six runs (phone, small phone, tablet, sideways, largest text, dim dark), in true black, light and **night look**; read every screenshot (first release).
- **Accessibility:** labels and roles everywhere; 48 dp; 4.5:1 in all themes **and night look** (amber `#C98A5C` on `#000000`, `#E0A070` on `#5A2A14`); charts speak; TalkBack on the Pixel 9a.
- **Backups both ways** (this release only); **Transfer**.
- **The household check:** two debug phones on a test Plenty Connect: one starts a feed, the other stops it; Need a hand? arrives; a log-only person can log but not delete; a daycare link logs and ends; Sync with another device and folder sync agree; a phone with no server works fully.
- **On the Pixel 9a:** `.debug` builds only; put the phone's settings back; leave Stay awake on. Declan click-tests.

## 15. Still open

1. **NFC stickers need a shell part.** Reading a sticker means an entry point that receives Android's NFC intent and passes the tag's text to Rust. Entry points are on the Standard's allowed list, but NFC isn't named. *Recommendation:* yes, as one small shell part in Plenty Core (`docs/SHELL.md`), shared with Plenty Code Scanner's NFC.
2. **Wear OS.** It's in the feature list, but a watch app is a separate build that Plenty Core can't make yet. *Recommendation:* leave it out of 0.1.0 and start it once the phone app is at 1.0.0; the lock-screen notification already shows on a paired watch.
3. **WHO growth band.** If the WHO data's licence can't sit in a GPL-3.0 app, the chart shows only the family's own numbers. *Recommendation:* check the WHO `anthro` package (GPL-3) and its data first; ask Declan only if neither works.
4. **Hospital bag and appointments without Plenty To Do or Plenty Calendar.** *Decided for Declan (change if wanted):* they live in Plenty To Do and Plenty Calendar when those apps are on the phone; otherwise Little Joey keeps them itself (`checklist`, `appointment`).
5. **Day starts at midnight.** *Recommendation:* keep midnight for totals (it matches the nurse's book); night sleep is still worked out by `night.from`.

## 16. Pictures and where the files go

| Picture | Shows |
|---|---|
| `20261214 Little Joey 00 Read me first.png` | What changed, where everything lives, the new features, the decisions |
| `20261214 Little Joey 01 First open.png` | 5.1 |
| `20261214 Little Joey 02 Use Plenty Connect.png` | 5.2 |
| `20261214 Little Joey 03 Step 1 Who it is for.png` | 5.3 |
| `20261214 Little Joey 04 Step 2 Sharing.png` | 5.4 |
| `20261214 Little Joey 05 Today on the way.png` | 5.21 |
| `20261214 Little Joey 06 Bubs here.png` | 5.22 |
| `20261214 Little Joey 07 Today.png` | 5.5 |
| `20261214 Little Joey 08 Today twins.png` | 5.6 |
| `20261214 Little Joey 09 Feed quick panel.png` | 5.7 |
| `20261214 Little Joey 10 Breastfeed timer.png` | 5.8 |
| `20261214 Little Joey 11 Bottle.png` | 5.9 |
| `20261214 Little Joey 12 Nappy quick panel.png` | 5.11 |
| `20261214 Little Joey 13 Log something else.png` | 5.10 |
| `20261214 Little Joey 14 Night look.png` | 5.12 |
| `20261214 Little Joey 15 Timeline.png` | 5.13 |
| `20261214 Little Joey 16 Trends.png` | 5.14 |
| `20261214 Little Joey 17 More.png` | 5.15 |
| `20261214 Little Joey 18 More Family.png` | 5.16 |
| `20261214 Little Joey 19 More Health.png` | 5.17 |
| `20261214 Little Joey 20 More Feeding.png` | 5.18 |
| `20261214 Little Joey 21 More Memories.png` | 5.19 |
| `20261214 Little Joey 22 Last 24 hours.png` | 5.20 |
| `20261214 Little Joey 23 Night shifts.png` | 5.23 |
| `20261214 Little Joey 24 Tandem feed.png` | 5.24 |
| `20261214 Little Joey 25 Already logged.png` | 5.25 |
| `20261214 Little Joey 26 Feeding light.png` | 5.26 |
| `20261214 Little Joey 27 Settings.png` | 5.27, §7.1 |
| `20261214 Little Joey 28 Settings Children.png` | §7.2 |
| `20261214 Little Joey 29 Settings Trackers and buttons.png` | §7.3 |
| `20261214 Little Joey 30 Settings Night look.png` | §7.4 |
| `20261214 Little Joey 31 Settings Plenty Connect.png` | §7.5 |
| `20261214 Little Joey 32 Settings Notifications.png` | §7.9 |
| `20261214 Little Joey 33 Settings Make it yours.png` | §7.11 |
| `20261214 Little Joey 34 Settings Privacy and security.png` | §7.12 |
| `20261214 Little Joey 35 Settings Your data.png` | §7.7 |
| `20261214 Little Joey 36 Lock screen widgets and tiles.png` | 5.36 |

Screens not drawn (the short forms in 5.10, the Pump form, the Report PDF, the baby book, Babysitter mode, the child's page, Routines and white noise, sick-day mode) follow the drawn screens and the Standard's shared pieces; the Report keeps the layout of page 26 of the 9 December designs.

**Where the files go** (in `/srv/plenty-inbox/2-New-Apps/Little-Joey/`):
- `Handovers/`: `20261214 Little Joey design handover 3.0.0.md` (this file).
- `Designs/`: the 37 pictures above and `20261214 Little Joey designs 3.0.0.pdf` (all of them in one file). `Little Joey.svg` and `.png` stay where they are.
- `9-Old/`: `20261214 Little Joey handover 2.3.0.md` and `20261209 Little Joey designs 1.0.0.pdf`, each with a row in its list.
- The card (`README.md`) and `Inbox-log.md`: Claude Code updates them when it files these.
