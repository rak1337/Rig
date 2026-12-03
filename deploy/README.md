# Deploying Rig on rakshak.dev

Rig has two builds, and only one of them can be hosted.

| Build | What it does | Where it runs | Address |
| --- | --- | --- | --- |
| `deploy/build-webhid.sh` (static) | landing page at `/`, lighting over WebHID at `/app/` | Cloudflare Workers static assets | <https://rig.rakshak.dev> |
| `./target/release/rig` (native) | lighting, presets, remaps, macros, hotkeys, idle, remote access | your Mac, loopback by default | optional tunnel, below |

## The static build

Cloudflare Workers Builds runs `./deploy/build-webhid.sh` on every push to `main`
and deploys `dist-webhid/` with the root [`wrangler.jsonc`](../wrangler.jsonc).
Other branches get a preview URL. The script assembles the HTML, the JS, the
stylesheet, the fonts, the landing page from `landing/`, an update notice and a
`version.json`:

```sh
./deploy/build-webhid.sh
python3 -m http.server 8080 --directory dist-webhid   # WebHID needs localhost or HTTPS
npx wrangler deploy                                   # manual deploy, same config
```

An open tab reads `version.json` on load, on focus and every 10 minutes, and
shows a *Reload* bar when a newer build is live.

Two limits of the static build, both inherent:

- Animations only run while the tab is visible. A still colour persists after the
  tab closes, because one report is enough; a moving effect does not.
- It cannot remap keys or run macros. Those need a system-wide event tap, which
  only a native process can install.

## Why the native build cannot be a Worker

A Worker runs on Cloudflare's machines, which have no USB bus and no keyboard
attached. The native build is the service that opens the device, renders frames
at 30 fps and installs the event tap for remapping and macros, so it runs on the
Mac next to the keyboard.

## Reaching the native build from elsewhere (optional)

```sh
# on the Mac, bound to loopback
RIG_TOKEN=$(openssl rand -hex 16) ./rig --no-open

# on the Mac, exposing only that port
cloudflared tunnel --url http://127.0.0.1:7311
```

Route a separate hostname such as `rig-remote.rakshak.dev` to the tunnel
(`cloudflared tunnel route dns`, example in
[`cloudflared.example.yml`](cloudflared.example.yml)) and put Cloudflare Access
in front of it. Never reuse `rig.rakshak.dev`, and never expose the native port
without Access: the service sends real keystrokes.

## Releases

Pushing a `v*` tag runs [`.github/workflows/release.yml`](../.github/workflows/release.yml),
which tests, builds, bundles `Rig.app` and publishes both to GitHub Releases.

## Analytics

`rig.rakshak.dev` uses Cloudflare Web Analytics (cookieless, no script in the
repository). The static page has no API on its origin. Keep every third-party
script off any hostname that fronts the native service.
