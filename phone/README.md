# Hearth on a phone

**A test, not a release.** This is Hearth 0.4.1 — the same rules and the same
screens as the desktop app — running on Android, with Holochain inside the app.

It is built on Holochain's own runtime for phones,
[holochain/runtime-tauri](https://github.com/holochain/runtime-tauri), pinned
to the commit that moved it to Holochain 0.7.2, which is what Hearth 0.4.1 runs
on the desktop.

## What has to match the desktop

A phone that differs from the desktop in any of these does not show an error.
It works perfectly on a network of its own and never finds anybody. Each is
written down where it is set, in `src-tauri/src/lib.rs`:

- **The Hearth package**, byte for byte the 0.4.1 release.
  `scripts/fetch-hearth.sh` downloads it and refuses it unless its fingerprint
  matches. It is never rebuilt here.
- **The app's name and network**: `hearth.rules.3`, in `Hearth-0.4.x`.
- **The servers**: Holochain's test server for both finding people and
  passing traffic. Holochain's default traffic server is a different one, and
  a phone left on it is turned away by every desktop.
- **The Holochain version**: 0.7.2.

## Building it

GitHub builds it: see `.github/workflows/phone.yml`. The installable file
(APK) appears under "Artifacts" on the run's page. Building it by hand needs
Linux or a Mac with nix; the commands are in that file.

## Not yet known

- Whether calls work on the phone. The microphone and camera permissions are
  asked for, but this is not tried.
- Whether choosing a photo or video works.
- How it behaves when the phone puts the app in the background.

## Known limits of a test build

- **Each new build has to replace the last by uninstalling first**, which
  deletes what was on the phone. Test builds are signed with a key made fresh
  for each build, and Android will not update an app signed with a different
  key. A fixed key would fix this; it is not set up yet.
- **No keystore password**, as on the desktop's first run.
