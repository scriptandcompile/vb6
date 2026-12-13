---
title: "vb6harness visual testing: Phase 3 Tier 3 screenshots"
author: ScriptAndCompile
date: 2026-12-13
branch: master
id: l-1aeb9d0e
scope: repo
status: active
src: agent
touches:
  - projects/vb6harness/Cargo.toml
  - projects/vb6harness/src/main.rs
---

Tier 3 (`visual run --screenshot`) screenshots the host renderers' HTML through headless Chromium driven by Playwright. Use the crate `playwright-rs` (the older `playwright-core` crate is deprecated), behind the optional `screenshot` cargo feature so the default `cargo test --workspace` gate never downloads the Node driver nor needs a browser. The pixel diff itself uses the vendored `image` crate: no `diff-img` crate is published on crates.io, so the mismatch percentage and the diff PNG are computed here.

Two Playwright gotchas cost the most time. (1) playwright-rs's `Playwright` handle has a Drop impl that shuts the Node driver down, because EOF on the driver's stdin is its shutdown signal. Holding the `Browser` alone is not enough: once the `Playwright` handle drops, every later new_page() fails with "Channel closed unexpectedly". Keep the Playwright handle alive beside the browser. (2) The vendored driver pins one Chromium revision while the local ms-playwright cache usually has another, so a default launch dies in BrowserNotInstalled: `LaunchOptions::executable_path` must point at a local build, which is why Tier 3 resolves the browser from --chromium <path>, then $VB6_PLAYWRIGHT_CHROMIUM, then the ms-playwright cache (preferring the headless shell). A plain `npx playwright install chromium` does not fix the revision mismatch. Launch with --force-color-profile=srgb --font-render-hinting=none --disable-lcd-text so captures stay byte-stable run to run.

The capture page has to draw the form surface exactly once. HeadlessRenderer omits the <div class="vb6-form"> wrapper TauriRenderer emits, and that wrapper carries the form's background, its border, and the positioning context for its absolutely-positioned children. Wrapping only the WASM fragment nests it inside the Tauri fragment's own wrapper, which offsets every control by that wrapper's 1px border and made 92% of the capture differ. Unwrapping the rendered wrapper and letting the shell re-draw it from the wrapper's own inline style (read out of the Tauri fragment rather than restated in the harness) brought both captures to pixel-identical.

Ruled out: the WASM capture is the host renderer's HTML, not the compiled WASM module driving a browser DOM — that needs the wasm-bindgen crate running in a browser, so it stays a stretch goal. The VB6 IDE ground truth (ide.png) stays in Phase 4: it needs the Windows VM.
