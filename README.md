# M605N DISTRIBUTION

<!-- made:blocks -->
## Block diagrams

Solid lines: audio or data. Dotted lines: side chain or control. What each block does: [BLOCKS.md](BLOCKS.md).

### M605N Distribution (stream descriptions only; no audio is processed)

```mermaid
flowchart LR
    M605N__input(["SOURCE SDP"])
    M605N__copy["REWRITE COPIES"]
    M605N__on{{"OUTPUT ON"}}
    M605N__announce(["ANNOUNCE"])
    M605N__input --> M605N__copy
    M605N__copy --> M605N__on
    M605N__on --> M605N__announce
```

<!-- /made:blocks -->

<!-- made:top -->
| Module | What it does | Live module | Archive document | Core code |
|---|---|---|---|---|
| **M605N Distribution** | ONE STREAM IN, EIGHT NAMED COPIES OUT | [#distribution](https://xtm.wbsps.ca/#distribution) | new; from [M605](https://github.com/WardBeckSystems/MODULES.AMPLIFIERS.M605-Audio-Distribution-Amplifier) | [wbs-dist](https://github.com/WardBeckSystems/M605N-Distribution.WBSps.ca/tree/main/rust/src) |
<!-- /made:top -->

The DISTRIBUTION bucket of the Ward-Beck XTM: ten M605N DAs (distribution amplifiers for
streams), M605N and M605N 2 … M605N 10. The number comes from the M605, the Audio Distribution Amplifier of the
Ward-Beck catalogue: one input, many outputs.

- The XTM shows it under **OUTPUTS → DISTRIBUTION**.
- The [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) does the announcing (crate
  `wbs-dist`, `/api/dist`, through the Discovery of the Tap).
- The user asked for it (user, 2026-12-04: "takes in a single n channel wide stream and makes n copies … so 8 outs …
  with new names … they are really the same stream … but with new SDPs over top of them").

A DA takes one stream of any width (1 … 64 channels): a SAP or RAVENNA stream on the network, or one of the
transmitters of the Tap. It makes eight outputs of it. No audio is copied: each output is the **same stream,
announced again under a new SDP**, with the same `c=` multicast group and `m=` port, and with:

| Field | Value |
|---|---|
| `s=` | The name of the output (default `<source> <n>`; the user can name it on the module) |
| `o=` | Its own session id, so a receiver sees eight sessions, not one |
| `i=` | The `i=` of the source, then `Distributed by M605N.2 OUT 3 from <source>` |

The outputs are announced on SAP, RAVENNA and / or NMOS. When the SDP of the source changes, its outputs are
announced again. When the source is gone, they are withdrawn.

## Manual

<!-- made:manual -->
The same manual is in the console: put the pointer on the module and press **?**.

### M605N Distribution

#### What it is for

The M605N gives one network stream eight names. Other equipment then finds eight streams, each with the name that you type. Use it to offer one programme to several studios or customers.

#### How it works

The module does not copy any sound. All eight outputs are the same stream with the same address and port, announced again under a new name. The input can be a stream from the network or a transmitter of this Tap. ANNOUNCE selects how other equipment finds the outputs.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **INPUT** | Shows the stream that the module announces. Click it to pick a stream, or NO INPUT. The name is green while the module hears the stream. |
| 2 | **Address screen** | Under INPUT, only while the module hears a stream. Shows the address and the port of the stream. A receiver of each output gets this one stream. |
| 3 | **Output lamps** | Each lamp lights while its output is announced. |
| 4 | **Output names** | Show the names of the eight outputs. Click one to type a new name of up to 24 letters. Green means announced, red means not announced. |
| 5 | **1 to 8** | Put each output on or off. All start on. |
| 6 | **SAP** | Announces the outputs with SAP (Session Announcement Protocol). It starts on. |
| 7 | **RAV** | Announces the outputs as RAVENNA streams. It starts off. |
| 8 | **NMOS** | Puts the outputs on the NMOS node of the Tap. NMOS (Networked Media Open Specifications) lets a controller find them. It starts off. |

#### How to offer one programme under several names

1. Click INPUT and pick the stream.
2. Click the first name in OUTPUTS, type the new name and confirm it.
3. Do the same for the other names that you need.
4. Push the numbers of the outputs that you do not need, so that they go off.
5. Push SAP until it is lit.

**Result:** The names turn green, and other equipment lists each of them.

#### How to change the programme behind all names

1. Click INPUT.
2. Pick the new stream.
3. Look that the names turn green again.

**Result:** The names stay, and they now lead to the new stream.

#### How to take one output away

1. Push the number of the output.
2. Look that its lamp goes out.

**Result:** The output is no longer announced, and the others stay.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| INPUT shows NO TAP. | The Audio Tap does not run on this computer. | Start the Ward-Beck Audio Tap. |
| All names are red. | No input is picked, the stream is gone, or no ANNOUNCE key is lit. | Pick a stream at INPUT and push SAP. |
| A key shows a yellow alarm. | TEST MODE of the Tap is off, and the Tap announces nothing on the network. | Switch TEST MODE on in SETTINGS, then push the key again. |
| One output stays red with RAV on. | Another device on the network already uses this name. | Click the name and type a different one. |

#### Good to know

- The bucket has ten M605N modules, from M605N to M605N 10.
- When the source stops, the module withdraws its outputs. It announces them again when the source comes back.
<!-- /made:manual -->

## Front

<!-- made:front -->
<img src="docs/front.png" alt="The front of the M605N Distribution" height="560">
<!-- /made:front -->

## In its bucket

<!-- made:bucket -->
<img src="docs/bucket.png" alt="The whole bucket: DISTRIBUTION in the XTM" width="100%">
<!-- /made:bucket -->

## Its board

<!-- made:board -->
Hold the model number M605N for 0.6 s: the board opens.

<img src="docs/pcb.png" alt="The board: IN, GUIDE, CIRCUIT, SETTINGS, OUT" width="100%">
<!-- /made:board -->

## How to use

<!-- made:use -->
Open the XTM at [#distribution](https://xtm.wbsps.ca/#distribution). The [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) must run on the same computer.

1. PICK the stream at INPUT.
2. WATCH SAP lit at ANNOUNCE: others find it.
3. PUSH a name in OUTPUTS to change it.
4. TYPE the new name.
5. WATCH OUTPUTS: each name turns green and bright.
<!-- /made:use -->

1. Find a stream at INPUT. Any stream that the Tap hears, or that it sends, is in the list. When the
   stream is heard, its address and port show below the screen.
2. Choose at ANNOUNCE how receivers find the outputs: SAP, RAV (RAVENNA) or NMOS. SAP is on at the start.
3. All eight outputs are on at the start. The number key next to a name switches that output off or on.
4. Push a name to type a better one, for example the name of the room that listens.
5. A lit lamp at the left of a name: that output is on the network. On the receiver, pick the stream by that name.

A dark lamp and a dim name: the output is not announced. Rest the pointer on the name to see why. If a key shows the yellow alarm TEST MODE, put TEST MODE on
in the Tap first: until then it announces nothing.

## Controls

| Control | What it does |
|---|---|
| INPUT | The stream that the DA distributes, on a dot-matrix screen. Green while the stream is heard (its multicast group and port show below it), else red. A click lists the streams, in the groups SAP / RAVENNA / THIS TAP. |
| OUTPUTS 1 … 8 | A screen with the name of the output. A click opens the dot keyboard to name it; ENTER with no text gives the default name again. While the output is announced, the lamp at its left is lit and the name is green and bright; else the lamp is dark and the name red and dim, so that it also shows in the looks with one screen colour. The key next to it switches that output on or off. |
| ANNOUNCE | SAP · RAV · NMOS: where the outputs are announced (SAP; RAVENNA by Bonjour + RTSP; the NMOS node of the Tap as IS-04 senders). |

Rest the pointer on a control to see its API call. Without the Tap, the modules are dim. The bucket polls once a
second, and only while it shows.

## Ins and outs

<!-- made:io -->
In: data only, no audio; out: data only, no audio.

Control by a protocol: each line of [Parameters](#parameters) has the same path in NMOS IS-12, NMOS IS-07 (a tally), Ember+ and SMPTE ST 2138. By RPC, `dist/1/input` is `GetDist1Input` and `SetDist1Input`; by OSC, the address `/dist/1/input`.
<!-- /made:io -->

## API

<!-- made:api -->
The Tap answers on `http://localhost:8467`. The answers below are from a Tap with no settings, cut where "…" stands. Send a body with `curl -s localhost:8467/<route> -d '<body>'`.

**`GET /api/dist`**

```json
{
  "das": {
    "DA": {
      "id": "DA",
      "from": "",
      "from_name": "",
      "heard": false,
      "protocol": null,
      "…": "10 more keys"
    },
    "DA.2": {
      "id": "DA.2",
      "from": "",
      "from_name": "",
      "heard": false,
      "protocol": null,
      "…": "10 more keys"
    },
    "DA.3": {
      "id": "DA.3",
      "from": "",
      "from_name": "",
      "heard": false,
      "protocol": null,
      "…": "10 more keys"
    },
    "DA.4": {
      "id": "DA.4",
      "from": "",
      "from_name": "",
      "heard": false,
      "protocol": null,
      "…": "10 more keys"
    },
    "DA.5": {
      "id": "DA.5",
      "from": "",
      "from_name": "",
      "heard": false,
      "protocol": null,
      "…": "10 more keys"
    },
    "DA.6": {
      "id": "DA.6",
      "from": "",
      "from_name": "",
      "heard": false,
      "protocol": null,
      "…": "10 more keys"
    },
    "DA.7": {
      "id": "DA.7",
      "from": "",
      "from_name": "",
      "heard": false,
      "protocol": null,
      "…": "10 more keys"
    },
    "DA.8": {
      "id": "DA.8",
      "from": "",
      "from_name": "",
      "heard": false,
      "protocol": null,
      "…": "10 more keys"
    },
    "…": "2 more keys"
  },
  "outs": 8,
  "sources": [
    {
      "key": "mine:wbs-flow-master-stereo",
      "name": "Master Bus",
      "protocol": "mine",
      "multicast_ip": "239.69.20.1",
      "port": 5004,
      "…": "2 more keys"
    },
    "… 167 more"
  ],
  "dry_run": true,
  "refused": null
}
```

**`POST /api/dist`**

```jsonc
{"id":"DA","sap":true}
   → {
     "id": "DA",
     "from": "",
     "from_name": "",
     "heard": false,
     "protocol": null,
     "multicast_ip": null,
     "port": null,
     "encoding": null,
     "…": "7 more keys"
   }
```
<!-- /made:api -->

```
GET  /api/dist                 {das: {DA: {…, outs: [8]}}, sources: [...], outs: 8, dry_run, refused}
POST /api/dist {id, from?: <source key> | "", sap?, ravenna?, nmos?}
               {id, out: 1…8, name?: text ("" = the default), on?: bool}
```

The ids are DA, DA.2 … DA.99 (the bucket: DA … DA.10); the face and the labels show them as M605N, M605N 2 ….
The ids did not change with the model number, so a client of the API needs no change. The Tap keeps them in `dist.json` next to its log. A Tap
whose install profile must not transmit, or with TEST MODE off, refuses a body that starts an output (409
`{"refused"}`), and `refused` tells why. The INPUT screen or the key that sent it shows the yellow dot alarm
**TEST MODE** until `refused` is null again. The registry
parameters (IS-07, IS-12, the API card, LOGIC) are `dist/<n>/input`, `sap`, `ravenna`, `nmos`, and
`dist/<n>/out/<k>/on`, `name`.

## Parameters

<!-- made:params -->
| Path | Label | Kind | Range | Unit | Step |  |
|---|---|---|---|---|---|---|
| `dist/<n>/input`, n = 1 … 10 | M605N · INPUT | text | – | – | – | get, set |
| `dist/<n>/sap`, n = 1 … 10 | M605N · SAP | bool | true, false | – | – | get, set |
| `dist/<n>/ravenna`, n = 1 … 10 | M605N · RAVENNA | bool | true, false | – | – | get, set |
| `dist/<n>/nmos`, n = 1 … 10 | M605N · NMOS | bool | true, false | – | – | get, set |
| `dist/<n>/out/<m>/on`, n = 1 … 10; m = 1 … 8 | M605N OUT 1 · ON | bool | true, false | – | – | get, set |
| `dist/<n>/out/<m>/name`, n = 1 … 10; m = 1 … 8 | M605N OUT 1 · NAME | text | – | – | – | get, set |

All of them, with their values now: `GET /api/params`.
<!-- /made:params -->

## Hooks and handles

<!-- made:hooks -->
### DSP and engine

Crate [`wbs-dist`](https://github.com/WardBeckSystems/M605N-Distribution.WBSps.ca/tree/main/rust/src)

| Public item | What it does |
|---|---|
| `fn would_start(body: &Map<String, Value>) -> bool` | Tells if this POST /api/dist body puts something on the wire (an output switched on, or a source given to a DA). |
| `fn status() -> Value` | Gives the state for GET /api/dist: each DA (the ten of the bucket, then the others), the sources, and why the outputs are refused. |
| `fn devices() -> Vec<wbs_plugin::Device>` | Gives the DAs as devices of the plugin (GET /api/plugins): the ten of the bucket, then the others kept. |
| `fn control(body: &Map<String, Value>) -> Result<Value, String>` | Does one POST /api/dist: the source and keys of a DA, or the name and switch of one output. |
| `fn copy_sdp(source: &str, source_name: &str, id: &str, output: usize, name: &str) -> String` | Gives the SDP of the source again, as output `k` of DA `id`: its own session id, the distribution in i=, and the name `name`. |
| `fn plug()` (`plugin`) | Plugs DISTRIBUTION into the host. |
| `fn parameters() -> Vec<wbs_plugin::params::Param>` (`plugin`) | Gives the parameters of the DISTRIBUTION bucket for the registry (`wbs_plugin::params`): each DA of the bucket (dist/&lt;n>/…: its source, its SAP (Session … |
| `fn load(saved: &Value) -> BTreeMap<String, DistributionAmplifier>` | Reads the DAs from saved JSON (JavaScript Object Notation). |
| `fn save_json(amplifiers: &BTreeMap<String, DistributionAmplifier>) -> Value` | Gives the DAs as saved JSON. |
| `const OUTPUTS: usize = 8` | The number of outputs of each DA. |
| `const RACK: [&str; 10] = ["DA", "DA.2", "DA.3", "DA.4", "DA.5", "DA.6" …` | The ids of the ten DAs in the DISTRIBUTION bucket. |
| `struct DistributionAmplifier` | One DA: its source, its three announce keys, and the name and switch of each output. |
| `fn valid_id(id: &str) -> bool` | Tells if `id` is a DA id: DA, DA.2 … DA.99. |
| `fn label(id: &str) -> String` | Gives what a person reads for a DA id: the model number of the face, "DA.2" → "M605N.2". |
| `fn wrap_id(id: &str, output: usize) -> String` | Gives the id of the wrapped stream of an output: "DA.2/3". |
| `fn default_name(source_name: &str, output: usize) -> String` | Gives the default name of an output: "&lt;source> &lt;n>", or "OUT &lt;n>" with no source. |
| `struct Source` | A stream that a DA can take: its key, name, protocol and SDP. |
| `fn sources() -> Vec<Source>` | Gives each stream that a DA can take: the streams on the network (with an SDP, by name, from Discovery), then the transmitters of this Tap. |
| `fn resync()` | Gives Discovery the outputs that can be on the wire now. |
| `fn start()` | Starts the thread that keeps the outputs on their sources: each second, it gives Discovery the outputs to announce. |

### Face

| Export | File | What it is |
|---|---|---|
| `const OUTPUTS` | [web/dist.ts](web/dist.ts) | The number of outputs of each DA. |
| `const fresh` | [web/dist.ts](web/dist.ts) | Makes a DA before the TAP answers: no input, eight outputs on, SAP (Session Announcement Protocol). |
| `const distribution` | [web/dist.ts](web/dist.ts) | The one client of the DAs. |
| `const DA_IDS` | [web/index.ts](web/index.ts) | The ids of the bucket: DA, DA.2 … DA.10. |
| `class DistributionView` | [web/index.ts](web/index.ts) | The DISTRIBUTION view: draws the ten DAs and handles the picks, keys and names. |

`data-*` handles (the code looks for them): `data-da-k`, `data-da-key`, `data-da-name`, `data-da-on`, `data-da-out`, `data-da-src`.

`data-*` marks (the face writes them; the XTM's shell or CSS reads them): `data-da`, `data-rack-units`, `data-title`.
<!-- /made:hooks -->

## Build with it

<!-- made:build -->
The crate `wbs-dist` is a member of the workspace of the [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap), where this repo is `modules/Distribution.WBSps.ca`. It builds there, not alone. Another crate of the workspace uses it with:

```toml
[dependencies]
wbs-dist = { path = "../../Distribution.WBSps.ca/rust" }
```

The example [rust/examples/use_it.rs](rust/examples/use_it.rs):

```rust
//! Announces one stream two times: the same multicast, two names, two sessions.

use wbs_dist::copy_sdp;

fn main() {
    let source = "v=0\r\no=- 1 1 IN IP4 192.0.2.1\r\ns=DESK\r\nc=IN IP4 239.0.0.1/32\r\nt=0 0\r\n\
                  m=audio 5004 RTP/AVP 97\r\na=rtpmap:97 L24/48000/2\r\n";
    // outputs 1 and 2 of the first DA
    let first_copy = copy_sdp(source, "DESK", "DA", 0, "STUDIO A");
    let second_copy = copy_sdp(source, "DESK", "DA", 1, "STUDIO B");
    assert!(first_copy.contains("239.0.0.1") && second_copy.contains("239.0.0.1"));
    println!("{first_copy}\n{second_copy}");
}
```

Build and test:

```sh
git clone --recurse-submodules https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap && cd Ward-Beck-Audio-Tap
cargo test -p wbs-dist
cargo run -p wbs-dist --example use_it

# the face, in the XTM
git clone --recurse-submodules https://github.com/WardBeckSystems/XTM.WBSps.ca && cd XTM.WBSps.ca
npm install && npx vite
```
<!-- /made:build -->

## Reuse it

<!-- made:reuse -->
- **As a Tap plugin**: `wbs-dist` plugs into the Audio Tap. Put it in the dependencies of `host/`; the host finds its `plug()`. Leave it out, and the Tap runs without it.
- **As a face**: the XTM mounts this repo as `Distribution.WBSps.ca/`. The face imports the parts that it shares (the module shell, the dot screens) from the `src/` of the XTM, so it runs inside the XTM or a page with that folder. The XTM uses it so (`src/app.ts`):

  ```ts
  mountLazy(distributionStageElement, () => import('../Distribution.WBSps.ca/web'), (loaded, element) => new loaded.DistributionView(element).build());
  ```
- **Licence**: Apache 2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE)). Keep the notices. Ward-Beck Systems is a trademark; the licence does not cover the name.
<!-- /made:reuse -->

- **The SDP copier alone.** `wbs_dist::copy_sdp` is text in, text out: no network and no state. Give it the SDP of a
  stream, and it gives the same stream under a new name and session. Its doc comment has an example that the test runs.
- **The whole DA, in a Tap.** Call `wbs_dist::plug()` in a host that has the plugins `wbs-aes67` and Discovery: the DA
  takes its sources from them, and Discovery announces the outputs.
- **From other software.** Use the API above, or the registry parameters `dist/…`.
- **The face.** `DistributionView` in `web/index.ts` draws the bucket into an element; `web/dist.ts` is the client
  alone. Both import shared files of the XTM (`../../src/…`), so they build inside it.

## Test

<!-- made:test -->
The tests and the procedure by hand: [TEST.md](TEST.md). From the XTM's folder:

```sh
node tools/module-test.mjs Distribution.WBSps.ca
```
<!-- /made:test -->

## MIDI 2.0

Each of the ten DAs of the bucket has a MIDI 2.0 device in the bucket OUTPUTS (plugin `dist`). The profile is a draft.

The draft profile is in [midi/README.md](midi/README.md) and `midi/profile.json`. A tool writes these files: do not edit them.

## Files

| File | Job |
|---|---|
| `module.json` | The card of the module: its board, this README and the checks read it |
| `web/index.ts` | The bucket (`DistributionView`): draws the ten DAs, handles the picks, keys and names, gives the API hover cards |
| `web/dist.ts` | The client of `/api/dist` (one poll a second while the rack shows) |
| `web/distribution.css` | The look of the screens and keys |
| `rust/src/lib.rs` | The crate root: the DAs, the ids, the sources, the sync to Discovery, `start` |
| `rust/src/copy.rs` | The SDP of each output: session id, name, `i=`, signal path |
| `rust/src/api.rs` | GET and POST /api/dist, the devices list, `would_start` |
| `rust/src/store.rs` | `dist.json`: load (and the move from `discovery.json`) and save |
| `rust/src/plugin.rs` | Plugs the rack into the Tap: routes, devices, the install profile, parameters |
| `rust/build.rs` | Writes the endpoint catalogue of the plugin |
| `test/module-test.json` | The view, the models, the crate and the API keys that `tools/module-test.mjs` checks |

The repo has two clones: the XTM mounts it as `Distribution.WBSps.ca/` (for `web/`), and the Audio Tap mounts it as
`modules/Distribution.WBSps.ca/` and builds `rust/` in its workspace (the `plugin/` contract of the Tap). The DAs
give their outputs to the Discovery of the Tap to announce (its service: `sources`, `put_owned`, `owned`).

## Install and deploy

The Audio Tap contains this module. The module has no install step of its own.

1. Install the Tap: [Linux steps](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap/blob/main/linux/README.md). Linux is the only build that is tested with system audio.
2. Open <https://xtm.wbsps.ca>. With the `-site` download, you can open <http://localhost:8467/> with no network.

To deploy a change, commit it in this repository. Then move the submodule pointer in the XTM and in the Tap.
To announce outputs, the install profile of the Tap must let it transmit, and TEST MODE must be on.

## Test this repository alone

A clone of this repository is enough: the shared crates come from git.

```sh
cargo test --locked --manifest-path rust/Cargo.toml
```

## Licence

Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
