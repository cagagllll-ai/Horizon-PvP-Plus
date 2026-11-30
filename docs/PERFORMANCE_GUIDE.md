# Horizon PvP+ — Performance guide

## Important capability boundary

The pinned native-mod API exposes mod-owned settings through `Host::setting` and `Host::set_setting`, but it does not expose a client-side setter for Horizon's video options or renderer configuration. `Host::run_command` runs a server-console command and is not a safe way to edit the local player's video settings. Therefore this mod must not claim that its Performance Mode changes render distance, shader quality, resolution scale, GPU clocks, chunk loading, or the Horizon renderer.

The in-mod **Performance Mode** is deliberately limited to Horizon PvP+'s own HUD: it skips the breathing animation, key glow halos, glass reflections, and decorative mouse-button highlights. This reduces the mod's draw calls and per-frame animation work. The likely FPS benefit is small because the HUD is not the main 3D renderer.

## Device target

The user's target is an Infinix HOT 60 Pro (X6885), with MediaTek Helio G200 and Mali-G57 MC2, 8 GB physical RAM, and a high-resolution 1.5K-class display. A 70 FPS result with shaders is a goal to benchmark, not a promise. Shader cost varies significantly by pack and its shadow, reflection, volumetric, and post-processing settings.

## Conservative starting profile

Change these in Horizon's own Video/Graphics options, not in the PvP+ mod settings:

| Option | Starting value | Why |
|---|---:|---|
| Graphics preset | Fast | Reduce expensive vanilla rendering paths |
| Render distance | 6 chunks | Strong reduction in visible terrain workload |
| Simulation distance | 5 chunks | Minimum supported value in the pinned options table |
| Clouds | Off | Avoid cloud rendering cost |
| Particles | Minimal | Reduce particle workload |
| Biome blend radius | 0 | Avoid blending a large neighborhood of biome colors |
| Entity distance | 0.5 | Minimum supported scale in the pinned options table |
| Entity shadows | Off | Remove entity shadow work |
| Mipmap levels | 0–2 | Trade some distant texture quality for lower texture work |
| Frame-rate limit | 90 initially | Avoid forcing 70 before measuring; use 70 only if it improves frame pacing and heat |

These are starting points, not universal best settings. With shaders enabled, also choose the shader pack's Low/Performance preset first; turn down shadow resolution/distance, volumetric lighting/clouds, screen-space reflections, ambient occlusion and expensive depth-of-field effects where the pack exposes them. Change one setting at a time and compare the same scene.

## Repeatable test

1. Use the same world, location, camera direction, weather and time of day.
2. Let the phone cool and close background apps before each run.
3. Record a 60-second baseline with shaders off, then a 60-second run with the intended shader pack.
4. Repeat with the conservative profile and compare average FPS plus frame-time spikes. A stable 50–60 FPS is better than a briefly high average with severe stutter.
5. Test after 10 minutes as well; thermal throttling can lower sustained performance.
6. If the shader run remains below target, lower shader quality/resolution before raising the FPS cap.

## What PvP+ may safely optimize

- Its own HUD draw-call count and animation work.
- Avoid unnecessary allocations and locks in per-frame hooks.
- Keep HUD elements optional and avoid expensive decorative effects in Performance Mode.

It cannot safely promise to optimize Horizon's terrain renderer, shader compiler, GPU driver, Android thermal policy, or the shader pack itself through the pinned native-mod API.
