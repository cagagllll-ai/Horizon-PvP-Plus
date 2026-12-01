# Horizon PvP+ module catalog

This is the intended unified catalog. Entries describe planned client-side features, not completed functionality. Modules remain **planned/inactive** until they have a real native implementation, a successful build, and a device test. Keystrokes, Mouse Buttons, CPS and FPS have source implementations; they are not device-verified. Coordinates and Direction Compass have source code that cannot work at the pin. No native module reaches the stock Android build at the pin; see `docs/design/README.md`.

## Combat

| Module | Intended behavior | Constraints |
|---|---|---|
| Custom Crosshair | Reticle shape, size, color and opacity | Visual only; no target automation |
| Hit Feedback | Optional local visual/audio confirmation when a hit is reported by supported client events | No fabricated hit events or packet inspection |
| CPS Counter | Count local left/right mouse clicks over a rolling one-second interval | Implemented in source; device verification pending; display only |

## Movement

| Module | Intended behavior | Constraints |
|---|---|---|
| Keystrokes | Show movement keys and pressed state | Implemented in source; device verification pending; local input only |
| Mouse Buttons | Show independent left/right pressed states and click counts | Implemented in source; device verification pending; local input only |
| Sprint / Sneak HUD | Show sprint and sneak state | Display state only |

## Player

| Module | Intended behavior | Constraints |
|---|---|---|
| Armor HUD | Show equipped armor icons and durability where the API exposes them | Read-only |
| Potion HUD | Show active effects and remaining duration where exposed | Read-only |

## Render

| Module | Intended behavior | Constraints |
|---|---|---|
| Entity Hitboxes | Optional outlines for visible entity bounding boxes | Visual debugging/accessibility only; no reach or attack changes |
| Damage Indicators | Local visual feedback for supported damage events | No server-authoritative manipulation |

## World

| Module | Intended behavior | Constraints |
|---|---|---|
| Coordinates | Display position and facing | Blocked at the pin: source calls `Host::camera`, which the client does not implement; read-only |
| Direction Compass | Cardinal/intercardinal heading indicator | Blocked at the pin for the same reason as Coordinates; read-only |

## Misc

| Module | Intended behavior | Constraints |
|---|---|---|
| FPS Counter | Display frame rate using a rolling one-second frame sample | Implemented in source; device verification pending; diagnostics only |
| Ping Display | Display latency when exposed by the client | Diagnostics; never claim a value when unavailable |

## Client

| Module | Intended behavior | Constraints |
|---|---|---|
| Theme & UI Scale | Adjust the client's panel theme, opacity and scale | Persist only through a verified storage path |
| Module Profiles | Save and restore module visibility/settings presets | Implement only after persistence is verified |

The implemented HUD modules can be enabled or disabled from Client Settings and from their module detail panel. Remaining catalog entries are still planned/inactive.

## Implementation order

1. Client shell lifecycle, open/close, category selection and touch hit-testing.
2. FPS and coordinates diagnostics (simple read-only data sources).
3. Keystrokes and CPS (local input events).
4. Crosshair customization.
5. Armor and potion HUD.
6. Visual entity/damage overlays only after supported render and event contracts are verified.
7. Profiles and persistence after a safe, documented config path is proven.

## Status rules

- **Planned:** catalog entry only; no behavior is implemented.
- **In progress:** code exists but has not passed build/device acceptance.
- **Implemented:** code builds and the feature works on the target Android build.
- **Verified:** acceptance tests have been repeated on the target build and documented.

Do not label a feature enabled merely because its UI row exists. Do not implement aim assist, auto-clicking, automated attacks, reach changes, trigger bots, packet manipulation, anti-cheat bypasses or other server-authoritative gameplay manipulation.
