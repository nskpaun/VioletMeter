# Violet Meter

A 100 MB daily mobile data budget for the Moto G Play 2024 running VioletOS. The native Rust dashboard shows the balance and lets you turn mobile data off or back on. Wi-Fi stays available.

![Setup, daily balance and the automatic cutoff, rendered with sample readings](preview.png)

## On the phone

Open **Settings → Mobile data → Allow Meter to control data**. Only a person at the phone can grant access. The switch starts off. Turning it off removes the limit and revokes Meter’s control. Data used before approval or while permission is off is outside the budget.

Open **Meter** on Home. The switch changes mobile data for the whole phone. A manual shutoff stays off until you switch data back on. The automatic pause ends on a new local day when the phone has synchronized its clock. Connect to Wi-Fi if the clock needs to synchronize after a restart.

## What counts

VioletOS Radio checks the combined size of incoming and outgoing IP datagrams for all apps, foreground and background. It stops before accepting a packet that would cross 100,000,000 bytes. The check continues when Meter is closed. The runtime saves small reservations before use, so a restart can consume up to 0.625 MB of unused credit. In-flight downlink packets, network overhead, retries and carrier rounding can produce a different total on the carrier bill. This is a device budget, not a billing guarantee.

## Build

Meter builds against the published VioletOS SDK, [`violet-os-sdk`](https://crates.io/crates/violet-os-sdk) on crates.io, so the app itself needs no VioletOS checkout. Run from this repository.

```sh
cargo test --locked
# On macOS, render sample PPM previews without a connected phone
cargo run --locked -- --preview
```

The complete developer image still comes from a VioletOS checkout that includes the optional Meter runtime, Radio and Settings changes on branch `codex/cellular-meter`. Follow that checkout’s Moto G Play 2024 prerequisites.

```sh
export VIOLET_METER_DIR="$PWD"
cd /absolute/path/to/VioletOS
python3 targets/moto-g-play-2024/build.py
```

Use the board’s normal storage-preserving installation process. A standalone USB app push cannot provide the system permission or packet gate. Builds without Meter support cannot enforce the limit. The app requests no network or Wi-Fi administration capability and sends no analytics.
