# Noxtarl

A Rust-first community chat client prototype with a dark, glass-inspired interface.

## Current status

This repository contains an interactive desktop UI prototype. It includes a channel
list, sample conversation history, local message composition, message search, a
member panel, and session-only display preferences. Messages are stored in memory
and disappear when the app closes. There is no network service, account system,
voice/video calling, file upload, or end-to-end encryption yet.

The UI is written in Rust with `eframe`/`egui`. The desktop client can be run on
platforms supported by those libraries; Android, iOS, web, and platform-specific
installers still need their own build and test setup.

## Run locally

Install a stable Rust toolchain, then:

```sh
cargo run
```

Run the Rust tests with:

```sh
cargo test
```

## Packaging

Build a native release binary with:

```sh
cargo build --release
```

An APK, Windows installer, macOS app bundle, and Linux package are not produced
by that command; each target needs a separately configured packaging pipeline.
Creating and distributing the app source is free, but operating a production
chat service (servers, storage, bandwidth, domains, and voice/video relays) may
have ongoing costs.
