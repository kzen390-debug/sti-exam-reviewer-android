# STI Exam Reviewer — Rust-Powered Android App

A brandable, offline-first Android exam reviewer built with a **Rust native core** (`rust-core`, compiled via `cargo-ndk` to `arm64-v8a` & `armeabi-v7a`) and an Android Kotlin/WebView shell (`android-app`).

## Features
- **All Quarters (Prelim to Final)** for *Fundamentals of Mixed Signals and Sensors* (Modules 01–06) and *Engineering Economics* (Modules 01–08), defaulting to **Finals**.
- **Built-in Exam Calendar** with STI College Kalibo BSCPE 3-1 Final Exam schedule (Dec 15–17, 2026).
- **Brandable UI** — customize App Name, School/Section Tagline, and Accent Color right inside the app (also reflected on the Wi-Fi share page).
- **Local Wi-Fi + QR Code Sharing (Powered by Rust)** — starts an embedded multi-threaded Rust HTTP server on your phone over LAN Wi-Fi (`:8765`), generates a crisp SVG QR code in Rust, and lets friends on the same Wi-Fi browse the reviewer or download your signed APK directly without internet.
- **Cloudflare Worker In-App Updates** — checks `https://sti-reviewer-updater.kaelbuilds-apps.workers.dev/latest` for new GitHub Releases and installs updates in-place.
- **Persistent Signing Key** — GitHub Actions signs every release APK with the same `reviewer_key` keystore stored in repository secrets so updates never conflict with existing installs.
