# Why joining a circle takes about ninety seconds

**Status: research, not conclusions. Nothing here has been measured yet** — see
*What would settle it* at the end. Written by Claude; the source references are
checked against the pinned versions, the explanation of the delay is a
hypothesis.

> ## ⚠️ Measured on 22 September 2026, and it is a different problem
>
> The section below is about two machines *finding* each other. A test that
> day found them finding each other quickly and then taking **about ten
> minutes for the joiner to actually be in the circle** — with a photograph
> and a two-minute video in the record.
>
> **The laptop's log says what happened**, and it is not the bootstrap
> backoff described below:
>
> - **83 gossip rounds timed out**, one roughly every twenty seconds, from
>   18:40:33 to 18:56:30. Sixteen minutes of rounds starting and failing.
> - Every one names the peer as
>   `https://dev-test-bootstrap2.holochain.org:443/…` — the address goes
>   through **Holochain's public development relay**, for two machines on the
>   same home wifi.
> - `ERROR integrate_dht_ops_consumer: database is locked` during a
>   fifty-second stall, so the workflow that files arriving data was fighting
>   for the database as well.
>
> **The cause is not that the video is large. It is that a large payload
> cannot finish inside a twenty-second gossip round over a relay**, so each
> attempt restarted instead of completing. Size and timeout together.
>
> ### Why it relayed: released Holochain cannot find a machine in the same room
>
> **Read in the source on 22 September 2026.** The whole of the iroh
> transport's configuration in kitsune2 0.5.1 is: `relay_url`,
> `relay_allow_plain_text`, `max_frame_bytes` (100 MiB, so frame size is not
> the limit), `connect_timeout_s`, and relay auth material.
>
> **There is no local discovery of any kind.** No mDNS, no LAN option. That is
> exactly what the Lightningrod Labs field-test build adds.
>
> So two machines on one home wifi:
>
> 1. have no way to find each other locally;
> 2. learn of each other only from the bootstrap server, which gives a **relay
>    address**;
> 3. are behind the same router, so a direct path needs hole-punching that
>    hairpins back through that router — and neither knows the other's local
>    address to try;
> 4. end up sending everything out to a relay on the internet and back.
>
> A twenty-second gossip round cannot move a two-minute video that way, which
> is what the 83 timeouts are.
>
> **This makes local discovery a performance fix, not only an offline one.** On
> 19 September, with the field-test build, those same two machines found each
> other in about a minute *with no internet at all*. With local addresses the
> media would move at wifi speed instead of through somebody else's data
> centre.
>
> Firewall exclusions would not fix it. They might help hole-punching, but
> without local discovery the two machines never learn each other's local
> addresses to punch to.
>
> Three levers, in the order they are worth trying:
>
> 1. **Local discovery.** Build the current rules against the field-test
>    Holochain and repeat the join with media. If ten minutes becomes seconds,
>    that is the answer, and the conclusion is that Hearth needs local
>    discovery in a release — which is already the standing question for
>    upstream.
> 2. **Stop making a joiner take the media.** A cell can run at
>    `target_arc_factor: 0` — read without storing. A professional's laptop
>    should not be accumulating copies of somebody's family photographs in any
>    case.
> 3. **Smaller pieces.** Three megabytes per piece is fixed in the rules, so it
>    can only change in this migration batch, before release. If a round cannot
>    move 3 MB in twenty seconds, it may move 512 KB.
>
> 4. **A direct side channel, on official Holochain.** *Added 24 September
>    2026, an idea and not a plan.* Lightningrod Labs published
>    [`@lightningrodlabs/webrtc-peer`](https://lightningrodlabs.org/blog/webrtc-peer/)
>    on 23 September: WebRTC connections introduced through Holochain's own
>    messages, so no introduction server is needed. WebRTC tries each device's
>    home-network address first, so two machines in one house would likely
>    connect directly *even on released Holochain*, which cannot find them
>    itself. A video could then go device to device at wifi speed. The
>    catches: both devices must be on at once; the media still lives in the
>    circle's records, so Holochain would copy it again the slow way
>    afterwards unless the receiving device is told it already has it; and it
>    is a second networking system to keep working. Worth coming back to only
>    if the local-discovery build stops being an option. Across different
>    networks it needs a relay (a "TURN" server) somebody runs, as they say
>    themselves.
>
> The rest of this page stands: it is about a different part of the same
> journey, and that part behaved well in the same test.

> ## What 0.4.3 changes, 18 December 2026
>
> Read in the source at `holochain-0.7.2` (kitsune2 0.5.4) and in the
> holder's own log from 17 December, when an Android phone joined a circle
> held on a Windows PC.
>
> - **Hearth wrote before it had found anybody.** A knock was written in the
>   same second its waiting room was entered, and an introduction in the same
>   second as joining. A new cell is a network with nobody known in it yet,
>   so the publish found no peers (`NoPeersForLocation` in the log) and is
>   only tried again about every five minutes; the signal that should have
>   told the holder was dropped the same way. **0.4.3 waits until the
>   conductor can see the other device** (`AppWebsocket.agentInfo` for that
>   cell's DNA, up to 30 seconds) before knocking or introducing itself.
> - **Publishing goes only to peers whose announced storage arc covers the
>   data** (`get_peers_for_location`, `holochain_p2p/src/spawn/actor.rs`). A
>   newcomer announces an empty arc until it has caught up, so nothing is
>   pushed *to* it; it has to ask. Hearth's reads already ask the network.
> - **The bootstrap poll backs off to five minutes regardless of results**
>   (`poll_task`, `kitsune2_core/src/factories/core_bootstrap.rs`). 0.4.3 sets
>   `coreBootstrap.backoffMaxMs: 30000` on the desktop app and the phone, as
>   Moss does.
> - **Both screens looked every twenty seconds.** 0.4.3 looks every three
>   seconds for three minutes after a knock, an answer or an arrival.
>
> Not available on Holochain 0.7: letting an app hand over the other device's
> details directly (`AppRequest::AddAgentInfo`, holochain#5955, on the 0.8
> line), which would let the address itself carry them; and kitsune2#642, a
> fix for a restarted device's old address being kept (0.6.0-dev only).
> The bootstrap server itself answered in about 0.15 s, so it is not the
> bottleneck.

Prompted by an observation from walking the app: after Dave pastes his
invitation, it takes roughly a minute and a half before Pam's machine knows
anything about him. The fair objection alongside it: Volla phones were making
*phone calls* over Holochain 0.6.1, so this is not a platform that is
inherently slow, and we have not tuned a single thing.

## What is actually slow

Almost certainly **peer discovery**, not messaging.

Every circle is a clone, so **every circle is its own DHT space with nobody in
it**. When Dave joins he publishes himself to the bootstrap server. Pam does
not find out because she is told — she finds out because she *asks*, and she
is not asking very often by then.

`CoreBootstrapConfig` (kitsune2_core 0.5.1, `factories/core_bootstrap.rs`):

| setting | default |
| --- | --- |
| `backoff_min_ms` | 5 seconds |
| `backoff_max_ms` | 5 minutes |

Pam's node has been sitting in an empty space finding nobody, so its poll
backoff has already grown well past five seconds by the time Dave arrives. She
is not slow to react to him; she is not looking yet. **That is the best
candidate for most of the ninety seconds.**

## What is not the problem

**Gossip cadence.** `K2GossipConfig` (kitsune2_gossip 0.5.1, `config.rs`) has a
steady-state `initiate_interval_ms` of 2 minutes, which sounds damning, but a
node doing initial sync uses `initial_initiate_interval_ms` — **1 second** —
and `initiate_burst_factor` of 3 exists precisely so a node that has just
joined can sync faster than the normal rate limit allows. Once two peers know
about each other, this is built to be quick.

**Publishing.** The publish workflow is triggered directly by
`call_zome_workflow` (holochain 0.7.0,
`core/workflow/call_zome_workflow.rs`), so writing something pushes it out at
once. There is also a 60s–5min background loop, but that is a backstop, not the
main path. The 5-minute `min_publish_interval` rate-limits *re*-publishing the
same op; it does not delay the first one.

**So once people have found each other, updates should be quick** — seconds,
not minutes. Two independent mechanisms deliver them: the author publishes to
the authorities, and this app's own reads (`GetStrategy::Network`) ask the
network directly every time it looks. Gossip is the safety net under both.

## Why the Volla comparison is not like for like

A call is between two peers who have **already** found each other and hold an
open connection; the audio never touches the DHT. What we are timing is two
strangers meeting in a space that came into existence seconds ago. A call never
pays this cost, and neither do we — but we pay it once per circle, at exactly
the moment somebody is watching to see whether their invitation worked.

## The levers, and where they live

The conductor's `advanced` network config **is** the kitsune module-config map
— our own running conductor shows `irohTransport` sitting in it. The keys are
camelCase (`#[serde(rename_all = "camelCase")]` on both config structs), so:

```jsonc
// conductor-config.yaml -> network.advanced
{
  "coreBootstrap": { "backoffMinMs": 5000, "backoffMaxMs": 30000 },
  "k2Gossip":      { "initiateIntervalMs": 15000 }
}
```

Nothing in Holochain needs patching to try this.

## Two cautions

**Measure before tuning.** The backoff explanation above is the best-supported
hypothesis, not a measured fact. Tuning against a guess is how you end up with
numbers that are worse and a story about why they should be better.

**Do not tune the demo into a lie.** Aggressive settings would make this feel
instant on one laptop and would tell us nothing about a district nurse's phone
on mobile data. Defaults exist to protect batteries and bandwidth on real
networks. If we tune, it should be an explicit demo profile *next to* a
realistic one, and any claim we make in public should quote the realistic one.

## The cost that tuning will not remove

Clone-per-circle means **every new circle pays full discovery**. That is the
price of the design that makes circles cheap to re-form — which is what the
answer to revocation rests on. It is a trade to state plainly, not a bug to
fix.

## What would settle it

A timestamped trace of one join, which the conductor logs already carry at
debug level:

1. Dave's agent info reaches the bootstrap server
2. Pam's node next polls the bootstrap server ← *the suspected wait*
3. Pam learns Dave's agent info
4. First gossip round between them
5. Dave's introduction becomes readable on Pam's machine

If the gap is between 1 and 3, it is discovery and the bootstrap backoff is the
lever. If it is between 3 and 5, it is gossip and the answer is elsewhere.
Until that trace exists, this document is a hypothesis with references.

## What 0.4.4 changes, 18 December 2026

Two more steps, each measured on a Pixel 8 Pro joining a circle held on the
Windows app:

- **Connecting while the person types.** Once a whole address is scanned or
  pasted, the phone enters the waiting room and finds the holder's device
  (32 ms, measured) before "Ask to join" is pressed. Nothing is sent and no
  name leaves the device until then.
- **The key is waiting on arrival.** A knock carries the encryption key the
  newcomer will use in the circle, and "Let them in" seals the circle's keys
  to it there and then. Before, the key could only follow once they had
  arrived and published one, which was about a minute of "this record cannot
  be opened". After: about 4 seconds.

The deeper cause of the first-join delay is in Holochain, not Hearth: a
device announces an empty storage arc in a space until its first successful
gossip round, so a holder alone in a new circle or room is a target for
nothing (kitsune2 `local_agent_join`). Not changeable from an app on 0.7.

Measured end to end, with the holder's app freshly restarted: about 26
seconds from "Ask to join" to reading the record, including the holder
noticing the knock and pressing the button. It was about three minutes the
same morning.

## An edit reaching everybody else, 23 December 2026

Until now nothing said when the record had been edited. A reader's app looked
every 20 seconds, so a change could sit unseen for that long after it had
already arrived, and coming back to Hearth on a phone could show the old words
for just as long.

- **Saving now tells the circle.** Each member's app is told which version to
  look for, and none of its words. It asks every two seconds, for up to a
  minute, whether that version can be read yet. Only the holder can send it,
  and nobody removed is told. It is sent after the save, so saving never waits
  for it.
- **Coming back looks at once,** instead of at the next 20-second look, and
  then every three seconds for half a minute.

Measured with two copies on one computer: six edits reached the reader's
screen between 0.2 and 1.4 seconds after Save was pressed, and coming back
after an edit made while hidden showed it in 0.2 seconds. The
20-second look is unchanged and still catches anything this misses.

Between a Windows PC and an Android phone, timed by hand the same day, one
try each: an edit on the PC showed on the phone in about 1 second. After the
phone had been locked for half a minute it took about 10 seconds from
unlocking, of which about 7 were the phone's connection coming back (first
traffic from the PC in the phone's log). That is why it now keeps looking
quickly for a while: the single look on return came too early, and the next
could have been 20 seconds away. The first copy of the record reaching a newly
joined phone took 47 seconds that evening, against about 4 on 18 December;
both devices' first gossip rounds timed out, which is the likely reason.
