# MIDI 2.0 profile: Distribution.WBSps.ca

Draft, under the development manufacturer identifier 7D. Written by `midi2_profiles.py` of the site building tools; do not edit by hand.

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

Profile `7D 00 00 02 01`. Resources: ResourceList, DeviceInfo, X-State, X-ParameterList, X-Blocks, X-Blocks.

Blocks and connections: [BLOCKS.md](../BLOCKS.md).

The order is that of every control protocol of the Tap: the inputs, then the named parameters, then bare numbered controls.

### Inputs (source connected, signal state, level)

| Parameter | Kind |
|---|---|
| `inputs/dist/da-read-N/source` | text |
| `inputs/dist/da-read-N/state` | enum |
| `inputs/dist/da-read-N/level_db` | number |
| `inputs/dist/da_N-read-N/source` | text |
| `inputs/dist/da_N-read-N/state` | enum |
| `inputs/dist/da_N-read-N/level_db` | number |

### Parameters

| Parameter | Kind |
|---|---|
| `dist/N/input` | text |
| `dist/N/nmos` | bool |
| `dist/N/out/N/name` | text |
| `dist/N/out/N/on` | bool |
| `dist/N/ravenna` | bool |
| `dist/N/sap` | bool |

An input reads `null` when nothing is connected, `connected` when the Tap does not measure it, `silent` or `active` when it does. A level is given only while the state is `active`.
