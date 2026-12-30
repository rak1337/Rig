# Changelog

## 1.3.1

- turning off "Let this app drive the lights" now hands them back to the keyboard. Rig used to keep drawing
- Typing rings travel and Reactive keys fade. Both used to last a single frame
- Reactive in the browser lights the keys you press, while the page is in front. It used to twinkle at random
- "Connect keyboard" and "Add a layer 2 remap" no longer touch what is above them

## 1.3.0

- Rig no longer crashes when the keyboard isn't plugged in
- the preview goes dark after a bright effect such as white Static; some colours used to stay
- a colour that isn't six hex digits falls back to the default; an accented letter in one could crash Rig
- after importing a backup, a new preset, profile or macro gets its own id. It used to
  share one with an imported item, so deleting one deleted both
- if the saved state can't be read, Rig keeps it as `state.unreadable-1.json` next to
  `state.json` and says so. It used to start empty and overwrite your presets and macros
- letting go of the Hypershift key before a layer 2 key no longer leaves that key stuck down
- "Dim when idle" rounds to whole minutes. Typing 1.5 made every later change fail
- the preview shows the effect you pick even when no keyboard is connected
- `rig --probe` and `rig --test` use the keyboard given with `--pid`
- the Speed control shows for Wave, Spectrum and Breathing, and no longer for Reactive and
  Typing, which ignore it
- stopping a macro recording with no keys pressed now says so
- remaps show the bracket keys as `[` and `]`, not "Bracket left" and "Bracket right"
- the console names the keyboard you chose with `--pid`, not always the TE Chroma
- the Device tab says that remaps and macros run on the Mac, as the Keys tab does
- rig.rakshak.dev/app: brightness is applied once. At 50 the keyboard was lit at about 25
- rig.rakshak.dev/app: a still effect such as Static reaches the keyboard as soon as you
  connect it
- rig.rakshak.dev/app: the empty colour wheel in the Color card is gone. Colours are still
  picked by hex code or from the palette
- rig.rakshak.dev: browsers keep the two fonts for a year. Their addresses carry a
  hash, so a changed font still arrives at once
- other websites can no longer call Rig's API. Any page open in the browser could
  change the lights, import a backup or play a macro as real keystrokes. Rig now
  answers only its own pages, and scripts have to send `Content-Type: application/json`
- a preset from an imported backup can't run a script through its colour
- `/webhid`, an old test page that nothing linked to, is removed

## 1.2.0

- rig.rakshak.dev serves its fonts as subset WOFF2 (775 KB of TTF down to
  107 KB); the binary still embeds the TTFs
- rig.rakshak.dev opens on a landing page (features, comparison, install,
  download); the WebHID lighting console moves to `/app/`
- the WebHID build is live at <https://rig.rakshak.dev>, deployed by Cloudflare
  Workers Builds on every push to `main` from the root `wrangler.jsonc`
- the WebHID page shows a Reload bar when a newer build is live
  (`version.json`, written by `deploy/build-webhid.sh`)
- `deploy/README.md` describes the rakshak.dev setup; the unused
  `deploy/workflows/deploy-static.yml` is gone
- the README follows the standard layout shared by all rakshak.dev projects, and the
  repository's website link points at rig.rakshak.dev

## 1.1.1

- `rig --help` lists every flag, including `--pid`, `--host`, `--token` and
  `--test`, and prints the version
- `Rig.app` takes its version from `Cargo.toml`, so a release is one bump
- the release workflow runs on `macos-latest`, after `macos-14` stopped being
  offered; the stale copy in `deploy/workflows/` is gone
- `actions/checkout@v5` in CI, off the deprecated Node 20 runtime
- the README gains a short release checklist

## 1.1.0

**Look**
- a new mark: a 5 × 5 key grid with the lit keys spelling R, used for the app
  icon, the console header and a new favicon (`/favicon.svg`, also shipped in
  the WebHID build)
- light and dark README banners and a social preview, all rendered by
  `assets/make_brand.py`

**Docs**
- the README is rewritten: quick start, supported hardware, every CLI flag
  (including `--pid`, `--host`, `--token`), architecture and troubleshooting
- it now says plainly that a still look stays on the board after Rig quits;
  only animation and the key features need Rig running

## 1.0.0

First release. Tested against a BlackWidow Tournament Edition Chroma
(`1532:0209`, firmware 1.03) on macOS.

**Lighting**
- 13 effects: static, wave, spectrum, breathing, reactive, fire, starlight,
  ripple, gradient, marquee, comet, typing and off, all rendered by one
  pipeline so a colour means the same thing in every mode
- per-key painting against the board's real 6 × 22 matrix
- brightness, gamma and per-channel gain calibration
- the preview is fed the frame that was actually sent, so it cannot drift

**Keys**
- system-wide remapping through a CGEventTap
- macros with recorded timings, playable from the console or bound to a key
- Hypershift: a second remap layer while a chosen key is held
- global shortcuts: ⌃⌥L lights, ⌃⌥→ next effect, ⌃⌥↑ ↓ brightness

**Around it**
- per-app profiles, presets, idle blanking, gaming mode, macro indicator,
  driver-mode handoff
- state, presets and profiles in `~/Library/Application Support/Rig`
- `--install-login` to start at login and restore the saved look
- `--host` with token auth for the local network, loopback by default
- a server-less WebHID build for lighting only

**Packaging**
- `scripts/bundle.sh` produces `Rig.app` with an icon and a stable bundle id
- CI runs the tests and a release build; tags publish a binary and an app bundle
