# Test: M605N DISTRIBUTION

Ten DAs: one stream in, eight outputs. Each output is the same stream, announced again under its own SDP.

## Automated test

From a clone of this repository alone: `node test/run.mjs` (it fetches the shell that
[module-interface.json](module-interface.json) names and writes `test/results/`; the guide is "Test a module" in the XTM's
[docs/SDK.md](https://github.com/WardBeckSystems/XTM.WBSps.ca/blob/main/docs/SDK.md#test-a-module)).

Run this command in the XTM ([XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca), where this repo is a
submodule):

```sh
node tools/module-test.mjs Distribution.WBSps.ca
```

The command uses [test/module-test.json](test/module-test.json). It checks these items:

| Check | What it checks |
|---|---|
| Links | Each link in the Markdown and HTML of this repo goes to a file that git tracks, and each `#anchor` goes to a heading. |
| `cargo test -p wbs-dist` (in the checkout of the Audio Tap) | The ids, their labels (M605N.2) and the default names. The SDP of an output (same stream, own name and session, `i=`, signal path). The outputs wanted and the error of a lost source. Save and load. Which bodies start an output. The devices list (the ten DAs). The install profile refuses an output on, but not off. Each registry parameter reads a value, and each set body parses. |
| The XTM, headless, on OUTPUTS → DISTRIBUTION | Min. 10 modules. M605N and M605N 10 show. 80 `.da-row` items. With a made-up answer of the Tap: the lamp of an announced output is lit, the lamp of the next is dark. No part is outside its module. No script error. |
| `GET /api/dist` (only when the Tap answers on :8467) | Status 200, JSON with the keys `das`, `outs` and `sources` |

Exit 0: each check passed or was skipped. On a failure, the reason is below the summary table. The screenshot is in
the scratch folder.

## Test by hand

Start the Audio Tap (`http://localhost:8467`) and open the XTM.

1. Open OUTPUTS → DISTRIBUTION. Click the INPUT screen of a DA and pick a stream (SAP / RAVENNA / THIS TAP). Make
   sure that the screen is green while the stream is heard, with its group and port.
2. Push an OUTPUT key. Make sure that its screen goes green and its lamp lights while it is announced, and that a receiver elsewhere sees
   a new session with the name of the output (`s=`) and its own `o=`.
3. Click the screen of an output, type a name and push ENTER. Make sure that the output takes the name. Push ENTER
   with no text. Make sure that the default name comes back.
4. Switch ANNOUNCE SAP / RAV / NMOS. Make sure that the outputs show where they are announced.
5. Stop the source. Make sure that its outputs are withdrawn and that the screens go red.

Last test by hand: not recorded.

## Links

[.github/workflows/links.yml](.github/workflows/links.yml) checks each Markdown link on each push, each pull request
and each week (two at a time; a 429 counts as a pass). To check outside links too, add `--external` to the command
above.

## Test this repository alone

A clone of this repository is enough: the shared crates come from git.

```sh
cargo test --locked --manifest-path rust/Cargo.toml
```
