# Patches to the desktop packaging

Hearth's desktop app is assembled with [Kangaroo](https://github.com/holochain/kangaroo-electron),
which is cloned separately and is not part of this repository. These are the
changes Hearth needs on top of it.

**They live here because a fresh clone of Kangaroo does not have them, and
because the first of them is the difference between an upgrade and silent data
loss.** See [docs/upgrades.md](../docs/upgrades.md) for why.

## Applying them

From the Kangaroo clone (`hearth-desktop` on the build machine):

```bash
git apply /path/to/hearth/desktop-patches/01-pin-the-data-directory.patch
```

Then check it took:

```bash
grep -n "HEARTH_DATA_DIRECTORY" src/main/filesystem.ts
```

## The patches

### 01 — pin the data directory

**Without this, releasing 0.3.0 destroys every circle.**

Kangaroo names its data directory after the app version: `breakingVersion()`
returns `0.2.x` for any 0.2 release, and `0.3.x` for any 0.3 release. The
directory holds the conductor, the keystore and every circle. So the first
0.3.0 release starts a fresh conductor with a fresh keystore and a fresh agent
key, the old data sits on disk untouched, and the person has become a stranger
to everybody who knew them — with no error message anywhere.

This patch fixes the directory at `0.2.x`, which is where every installation of
0.2.0 to 0.2.4 already keeps its data. The name is now only a name.

Upgrading the rules is done instead by installing the new version alongside the
old one in the same directory, and carrying circles across — the rest of
[docs/upgrades.md](../docs/upgrades.md).

**Applied to the build machine's clone on 22 September 2026. Not yet in any
release.**

### 02 — install new rules alongside the old, as the same person

Two changes, and neither is finished work on its own: see *What is still
missing* below before building a release with this.

**The app id now carries the rules version.** `HAPP_APP_ID` was
`kangaroo.happ`, and Kangaroo installs that id once and never again. Shipping
new rules under the same id means nobody ever runs them. It is now
`hearth.rules.2`, and it changes when — and only when — the integrity zome
changes. `HEARTH_PREVIOUS_APP_IDS` lists what came before, so the app knows
where the older circles are.

**The agent key is reused.** Kangaroo generates a new one on every install. Beside
an existing installation that would make the person a stranger: invitations
would mean nothing, nobody would recognise them, and the circles they hold could
not be carried across. So if the conductor already holds an earlier version of
Hearth, its key is reused. Same keystore, same person, new rules.

**A token for every installed version.** `getEarlierAppTokens()` issues one per
earlier version of Hearth that is actually installed, `launch.ts` asks for them,
and `windows.ts` puts them in the page as `window.__HEARTH_EARLIER_APPS__`
beside the launcher's own environment. Empty on a first install.

The interface side is in this repository rather than in this patch: it connects
to each earlier version at startup, lists those circles beside the current ones
marked *"made with an older version"*, and routes every question about a circle
to the app that can answer it.

#### What is still missing

**The move across versions** — step 3 of
[docs/upgrades.md](../docs/upgrades.md). An older circle can be opened and read;
it cannot yet be carried to the new rules. The mechanism it will use (moving a
circle) is built and tested; what is missing is founding the new circle in the
*new* app rather than the old one.

**And it has never been run.** These patches type-check and the interface
passes its own checks, but no build has been made and no machine has been
through an actual upgrade. Nothing here should be trusted until a circle made
on 0.2.4 has been opened by a later version on two machines.

*Since overtaken: the upgrade was proven on two machines on 22 September, and
the move across versions was built on 23 September. See docs/upgrades.md.*

### 03 — new code under the same rules

**Without this, a release that changes only the code is ignored** on every
machine that already has the current rules installed.

Patch 02 makes the app id change only when the rules change. That is right for
the rules, and it leaves a gap: Kangaroo installs an id once and never again, so
0.3.0 — new code (passes), same rules — would show the new screens on top of the
old functions. Pressing *Make a pass* would fail with a function not found.

Holochain can swap a cell's code (its coordinator zome) in place, keeping all
its data: `update_coordinators`. On every launch, if the current app id is
already installed, this patch reads the coordinator out of the bundled hApp and
swaps it into every cell of that app — the lobby, every circle and every door,
since each clone has a DNA of its own. Once per launch rather than once ever, so
there is nothing to record and nothing to fall out of step.

**The rules are never swapped this way.** A change to the integrity zome is a
new app id and a circle carried across, as in 02.

**Written 23 September 2026, built into 0.3.0, not yet run on a machine that
had 0.2.7.** The first launch of 0.3.0 over 0.2.7 is the test: the log should
say *Brought the code up to date in N cell(s)*, and *Make a pass* should work.

### 04 — the third rules version (rules-3 and holochain-0.7.1 branches)

**Apply only when building an installer from the `rules-3` or `holochain-0.7.1` branch.** Never to a
build from `main`: that would install the current rules under the new id,
beside the same rules already installed, and the install would fail.

The integrity zome changed on `rules-3` (every locked item carries a version,
and is sealed to where it sits — see docs/encryption.md), so the app id moves
on as 02 says it must: `hearth.rules.2` becomes `hearth.rules.3`, and
`hearth.rules.2` joins `kangaroo.happ` on the list of earlier versions, newest
first. Nothing else changes: the agent key is reused from whichever earlier
version is installed, the data directory stays pinned by 01, and 03 keeps the
new app's code up to date on later launches. The interface already connects to
every earlier version on the list, so circles made under both older rules show
as "made with an older version" and can be carried across.

```bash
git apply -p0 /path/to/hearth/desktop-patches/04-third-rules-version.patch
```

**Written 25 September 2026. First built into an installer 16 October 2026 (0.4.0, with 05); started on a throwaway profile, installed as `hearth.rules.3` and enabled. Not yet tried on two machines.**

### 05 — Holochain 0.7.1 (holochain-0.7.1 branch, with 04)

Moves the desktop app to the Holochain 0.7.1 program, and the app to 0.4.0.
The checksums are the ones GitHub lists for the `holochain-0.7.1` release
assets, for both Holochain and lair (lair is still 0.7.1, but the release
ships its own build of it, with a different checksum). The JavaScript client
goes to 0.21.1, and `@holochain/hc-spin-rust-utils` to `0.700.1-rc.2`,
matching Kangaroo's own `main-0.7` branch.

```bash
git apply -p0 /path/to/hearth/desktop-patches/05-holochain-0.7.1.patch
npx yarn@1 fetch:binaries   # build:win does NOT do this: without it the old program is packed
```

⚠️ **`build:win` packs whatever is in `resources/bins/`.** The first 0.4.0
build on 16 October carried the 0.7.0 program, because the old binary was
still there. Delete it, run `fetch:binaries`, and check with
`--version` on the file under `dist/win-unpacked` before handing it over.

**The LAN build** takes 04 and 05 too, but its Holochain is Lightningrod Labs'
`holochain-0.7.1-mdns.5` (Windows checksum `0a74a345…`), put into
`resources/bins/` by hand as `holochain-v0.7.1-uk.topeuph.exe`. Do not run
`fetch:binaries` there: it would fetch stock Holochain.


### 06 — Holochain 0.7.2 (from Hearth 0.4.1, with 04 and 05)

Moves the desktop app to the Holochain 0.7.2 program and the app to 0.4.1.
Nothing else: the zomes are the 0.4.0 ones, unchanged, because 0.7.2 runs code
built with hdk 0.7.1. Checksums are GitHub's for the `holochain-0.7.2` release
assets, Holochain and lair both.

```bash
git apply -p0 /path/to/hearth/desktop-patches/06-holochain-0.7.2.patch
npx yarn@1 fetch:binaries
```

Delete the old `holochain-v0.7.1-…exe` from `resources/bins/` first, or
`build:win` packs it beside the new one.

**The LAN build** moves to Lightningrod Labs' `holochain-0.7.1-mdns.13`
(Windows checksum `614c3059…`), which carries the 0.7.2 fixes and the same
`rustls` 0.23.46, and takes the 0.7.2 lair. Its config keeps
`holochainVersion: '0.7.1'`, because that names the file in `resources/bins/`.


### 0.4.2 — no patch

Hearth 0.4.2 changes only the screens (calls: the side that answers sends its
camera and microphone too). The desktop app needs nothing but `version:
'0.4.2'` in `kangaroo.config.ts` and the new `hearth.webhapp` in `pouch/`. The
hApp inside is byte for byte 0.4.1's, so the DNA and every circle are unchanged.


### 07 — look for newcomers every 30 seconds (from Hearth 0.4.3)

Caps kitsune2's bootstrap poll at 30 seconds (`coreBootstrap.backoffMaxMs`)
instead of five minutes, so a device that has been in a circle a while notices
a newcomer sooner. Moss does the same. Apply to the LAN build too; its mDNS
block keeps the setting, because it spreads whatever `advanced` already holds.

```bash
git apply -p0 /path/to/hearth/desktop-patches/07-look-for-newcomers-every-30s.patch
```
