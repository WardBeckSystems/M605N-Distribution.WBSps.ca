# MIDI 2.0 profile: Distribution.WBSps.ca

Draft, under the development manufacturer identifier 7D. Written by `tools/midi2_profiles.py`; do not edit by hand.

## Profile messages (universal System Exclusive sub-ID 2)

| Sub-ID | Message |
|---|---|
| `20` | Profile Inquiry |
| `21` | Reply to Profile Inquiry |
| `22` | Set Profile On |
| `23` | Set Profile Off |
| `24` | Profile Enabled Report |
| `25` | Profile Disabled Report |

## dist (bucket OUTPUTS, 2)

Profile `7D 00 00 02 01`. Resources: ResourceList, DeviceInfo, State, X-Blocks.

Blocks and connections: [BLOCKS.md](../BLOCKS.md).

| Parameter | Kind |
|---|---|
| `dist/N/input` | text |
| `dist/N/nmos` | bool |
| `dist/N/out/N/name` | text |
| `dist/N/out/N/on` | bool |
| `dist/N/ravenna` | bool |
| `dist/N/sap` | bool |
