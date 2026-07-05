# chronos

A tiny kit for comparing clocks against each other. The premise: **a clock can't
measure time itself — only its drift against another clock built on different
physics.** So chronos puts your clocks side by side and shows you which one, if
any, is the odd one out.

## Modes

| command | what it does |
|---|---|
| `chronos tap` | your counting vs the machine's high-res clock (QueryPerformanceCounter / CLOCK_MONOTONIC) |
| `chronos check [seconds]` | the machine's monotonic vs wall clock vs (x86 only) raw CPU cycles |
| `chronos metronome` | a drift-free reference tick to count against |
| `chronos mark [expected] [logfile]` | time ANY external event — pendulum, microwave, GPS ticks, sunrise — and log the drift to a CSV |

## Build on desktop (Windows / Linux / macOS)

```
cargo build --release
./target/release/chronos tap
```

## Run it on an Android phone (Moto G6 = aarch64)

### Easiest: the web app — no install, no Termux ⭐

Android won't let you tap a loose binary and run it (shared storage is mounted
`noexec`, and every app is sandboxed). So the least-friction way onto any phone —
even an old one — is the browser build in [`docs/`](docs/index.html):

- Live URL (once Pages is on): **https://womp-womp.github.io/chronos/**
- Measures the same clocks native chronos does on ARM: `performance.now()`
  (monotonic) vs `Date.now()` (wall). Big touch buttons for Tap / Metronome / Mark,
  CSV export, works offline after first load.
- Open it in the phone's browser → menu → **Add to Home Screen** for an app icon.

Turn on hosting once: repo **Settings → Pages → Source: Deploy from a branch →
`main` / `docs`**. Wait ~1 min, then open the URL on the phone.

### Power-user: the native binary in Termux

Install [Termux](https://f-droid.org/packages/com.termux/) **from F-Droid** (the
Play Store build is abandoned).

### Fastest: compile right on the phone (no CI needed)

```
pkg update && pkg install rust git
git clone <your-repo-url>
cd chronos
cargo build --release
./target/release/chronos tap
```

### Or: grab the prebuilt binary from GitHub Actions

Every push builds a **static aarch64** binary (see
[.github/workflows/android.yml](.github/workflows/android.yml)).

1. Actions tab → latest run → download the `chronos-phone-aarch64` artifact.
2. Unzip it, get `chronos` onto the phone (Downloads folder is fine).
3. In Termux:
   ```
   termux-setup-storage        # once, to reach ~/storage/downloads
   cp ~/storage/downloads/chronos .
   chmod +x chronos
   ./chronos check 8
   ```

The CI target is `aarch64-unknown-linux-musl` (fully static, runs anywhere on the
device). For a native Android/Bionic build instead, swap the target to
`aarch64-linux-android`.

## ARM note

`check`'s raw cycle-counter column (RDTSC) is x86-only; on ARM it prints `n/a`.
Everything else works identically — which is the whole point: run `chronos` on the
**phone and the PC at once** and you're directly comparing two independent clocks.
