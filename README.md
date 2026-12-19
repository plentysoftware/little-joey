<p align="center">
  <img src="docs/icon.svg" width="112" alt="Little Joey icon">
</p>

<h1 align="center">Little Joey</h1>

<p align="center">
  <strong>Feeds, sleeps and nappies, shared live between parents.</strong><br>
  Free and open source, for Android. Private by design: no account, no ads, no tracking.
</p>

<p align="center">
  <a href="https://github.com/plentysoftware/little-joey/releases"><img alt="Beta version" src="https://img.shields.io/github/v/release/plentysoftware/little-joey?include_prereleases&label=beta&color=B95B3F"></a>
  <img alt="Android 8.0 or newer" src="https://img.shields.io/badge/Android-8.0%2B-B95B3F">
  <img alt="Licence: GPL-3.0" src="https://img.shields.io/badge/licence-GPL--3.0-0F1F3A">
  <img alt="No account, no ads, no tracking" src="https://img.shields.io/badge/no%20account%20·%20no%20ads%20·%20no%20tracking-grey">
</p>

<p align="center">
  <a href="https://github.com/plentysoftware/little-joey/releases"><img alt="Download the APK from GitHub" src="docs/badge-download-apk.svg" height="54"></a>
  <a href="https://littlejoey.plentysoftware.org/"><img alt="Get it on F-Droid from the Little Joey repo" src="docs/badge-fdroid.svg" height="54"></a>
  <a href="https://apps.obtainium.imranr.dev/redirect?r=obtainium://add/https://github.com/plentysoftware/little-joey"><img alt="Get it on Obtainium" src="https://raw.githubusercontent.com/ImranR98/Obtainium/main/assets/graphics/badge_obtainium.png" height="62"></a>
</p>

<p align="center">
  <a href="#install">Get it</a> ·
  <a href="#what-it-does">What it does</a> ·
  <a href="#build">Build it</a> ·
  <a href="#help">Help</a> ·
  <a href="#privacy">Privacy</a> ·
  <a href="https://plentysoftware.org/little-joey/">Website</a>
</p>

Little Joey is a baby tracker for two parents sharing live: simple at 3am, private, and working without a server. Before and after birth, twins and siblings from day one, and never medical advice.

> **Beta.** Little Joey is in beta (versions 0.x; the badge above shows the newest). It works, but expect the odd rough edge, and back up anything important. Releases are marked "(beta)". Please report anything wrong (Settings › Send feedback, or [Issues](https://github.com/plentysoftware/little-joey/issues)). **0.22.0 (beta), released 19 Dec 2026:** fixes from the first check on a real phone, on Plenty Core 0.33.0, the same shared code as every other Plenty app.

## What it does

- **Today:** one tap to start a feed or a sleep, or log a nappy. Running timers keep going when the app is closed, show on the lock screen with Carry on, Switch side and Done, and either parent can stop them.
- **Two parents, live:** when one of you logs a feed, the other's phone shows it. Straight to the other phone (pair by QR code), through your own [Plenty Connect](https://plentysoftware.org/apps/connect/) server (0.32.0 or newer), or just this phone.
- **Need a hand?:** one tap asks the other parent to come, even with their app closed.
- **Simple at 3am:** night look in warm amber with no white or blue light, big buttons, the feeding light, and night shifts with Swap tonight.
- **Before and after birth:** a big **Bub's here!** button. Twins and siblings from day one, with Feeding both.
- **Who looks after them:** share a child with family, or with daycare as **Log only** on their own phone: they add what they did and change only that.
- **Timeline and Trends:** search and delete, Last 24 hours, and your own numbers over time.
- **Health:** growth with the WHO middle line and band, medicines, vaccines and visits.
- **Feeding:** the stash with Use and Thaw, formula and stock, solids and pumping.
- **Memories:** firsts, moments and journal entries with photos (through Android's photo picker, with where they were taken removed), the baby book and a monthly photo card as PDFs.
- **Routines and white noise:** white, rain, fan, shush and heartbeat, the bedtime checklist, teething and potty.
- **Quick to reach:** a home-screen widget, four Quick Settings tiles, three shortcuts, and NFC stickers for one-tap logs.
- **Your data:** a backup a day (the newest 7, in a folder you pick if you like), CSV, Baby Buddy both ways, and a PDF for the nurse or GP.
- **Records, never advice:** Little Joey shows your own numbers. It never suggests doses or says an amount is right or wrong.
- **Make it yours:** terracotta, eucalyptus or dusk and peach, or any colour from the wheel; App lock and Hide from screenshots.

Not in 0.22.0 yet: Home Assistant (planned for later). **Syncing through Plenty Connect needs Plenty Connect 0.32.0 or newer.** An older server says it doesn't have Little Joey yet, and Little Joey tries again after the server is updated. Just this phone and two phones paired by QR code work with no server at all.

## Install

| | |
|---|---|
| **F-Droid** (recommended) | Add Little Joey's own repo: on your phone, open [https://littlejoey.plentysoftware.org/](https://littlejoey.plentysoftware.org/) and tap **Add to F-Droid**, or in F-Droid go to Settings → Repositories → + and paste the link below. Then search for Little Joey. |
| **Obtainium** | [Add Little Joey to Obtainium](https://apps.obtainium.imranr.dev/redirect?r=obtainium://add/https://github.com/plentysoftware/little-joey), or add `https://github.com/plentysoftware/little-joey`. |
| **APK** | Download it from [Releases](https://github.com/plentysoftware/little-joey/releases): `arm64` for most phones, `armv7` for older ones, `x86_64` for emulators. |

```
https://littlejoey.plentysoftware.org/repo?fingerprint=35AD9730B55364F48CE48602EB31519B30DEA5BA7ABDB646788415FB89D772A5
```

Little Joey is signed with the same key as every Plenty app, so all three give you exactly the same app. To check you have the
real thing (SHA-256):

- App signing certificate: `1A:5E:1A:45:D5:A3:11:F2:80:6E:65:D2:73:CE:D9:68:AE:A7:37:F7:D7:0C:9C:5C:8E:B4:BF:E6:2A:45:D8:3B`
- F-Droid repo key: `35:AD:97:30:B5:53:64:F4:8C:E4:86:02:EB:31:51:9B:30:DE:A5:BA:7A:BD:B6:46:78:84:15:FB:89:D7:72:A5`

## Help

<details>
<summary><b>Do I need a server?</b></summary>

No. Little Joey works on one phone, or two phones paired by QR code (Settings › Sync with another device). A [Plenty Connect](https://plentysoftware.org/apps/connect/) server you run at home adds sharing with family and daycare, and keeps everyone in step from anywhere (Plenty Connect 0.32.0 or newer).
</details>

<details>
<summary><b>How do I join our Plenty Connect?</b></summary>

Settings › Plenty Connect › Join Plenty Connect (or Join Plenty Connect on the first screen): scan the QR code from your server's web page (Add a device), or paste the join link. If another Plenty app on the phone is already joined, Little Joey offers to use the same household in one tap.
</details>

<details>
<summary><b>How do daycare or grandparents log?</b></summary>

Open the child's page and share them: **View**, **Log** or **Edit**. With **Log**, they use Little Joey on their own phone, add what they did, and change or delete only what they logged.
</details>

<details>
<summary><b>Does it give medical advice?</b></summary>

No. It keeps your own records and shows your own numbers. For advice, ask your nurse, GP or Healthdirect (Last 24 hours has a button to call them).
</details>

<details>
<summary><b>Can I move from another tracker?</b></summary>

Yes, from Baby Buddy (both ways) and from a CSV file: Settings › Your data.
</details>

## Build

Little Joey is written in Rust on [Plenty Core](https://github.com/plentysoftware/plenty-core) (its screens in
[Slint](https://slint.dev)). GitHub Actions builds every APK (`.github/workflows/build.yml`); to build one yourself:

```
git clone --recurse-submodules https://github.com/plentysoftware/little-joey
cd little-joey
cargo test --workspace
(cd crates/app && cargo ndk --platform 26 -t arm64-v8a -o jniLibs build --release)
./gradlew -p android assembleDebug
```

## Credits

- [Plenty Core](https://github.com/plentysoftware/plenty-core) (GPL-3.0), the Rust base every Plenty app shares, and [Slint](https://slint.dev) for its screens.
- The WHO Child Growth Standards tables come from the WHO's own [`anthro`](https://github.com/WorldHealthOrganization/anthro) package (GPL-3.0).
- Every library it uses, with its licence: [the credits page](https://plentysoftware.org/apps/credits/).

## Privacy

No ads, no account, no analytics, no tracking. Everything stays on your phone. It goes only to the people you choose, through your own Plenty Connect server or straight to their phone, sealed so only they can open it. Photos come in only through Android's photo picker, with where they were taken removed.

How each promise is kept, and how to report a security problem privately: [SECURITY.md](SECURITY.md).

## Part of Plenty Software

Little Joey is made by [Plenty Software](https://plentysoftware.org/), on Plenty Core, the Rust base every Plenty app shares.

## Licence

GPL-3.0. See [LICENSE](LICENSE).
