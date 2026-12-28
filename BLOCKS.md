# Block diagrams: Distribution.WBSps.ca

Written from `blocks.json` by `tools/block_diagrams.py`; do not edit by hand. Solid lines: audio or data. Dotted lines: side chain or control.

## M605N Distribution (stream descriptions only; no audio is processed)

Read from: [rust/src/copy.rs](rust/src/copy.rs), [rust/src/lib.rs](rust/src/lib.rs)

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

| Block | Role | What it does | Parameters |
|---|---|---|---|
| SOURCE SDP | input | SDP (Session Description Protocol) of the picked stream: heard on the network or sent by this Tap | `dist/N/input` |
| REWRITE COPIES | processor | Eight copies: new session number, new name, path step added; media address and audio unchanged | `dist/N/out/N/name` |
| OUTPUT ON | switch | Each of the eight copies on or off; all off while test signals are refused | `dist/N/out/N/on` |
| ANNOUNCE | output | Publishes the copies by SAP (Session Announcement Protocol), RAVENNA and NMOS (Networked Media Open Specifications); looked at each second, each 30 s when asleep | `dist/N/sap` `dist/N/ravenna` `dist/N/nmos` |
