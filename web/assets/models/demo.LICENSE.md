# Demo models

The three models are Innerscene assets released under [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/). The characters use MakeHuman and MPFB core assets under the same dedication.

| Asset | Original | Original SHA-256 | Game SHA-256 |
|---|---|---|---|
| `demo-sam.glb` | [Sam locomotion collection](https://www.innerscene.com/tools/library/3d-parts/locomotion-collection-sam-3d-person-animated-dc23800f) | `b29700eeba1607d879f85f0a93a58ad458d5397ec509226826b0868b2ce40777` | `f11dd8261babf7818ef23e7c7a19a8c29b737ad19e6b3f0a44b03d5f5d950ddd` |
| `demo-maya.glb` | [Maya idle animation](https://www.innerscene.com/tools/library/3d-parts/idle-standing-maya-3d-person-animated-22b686d6) | `0b69384998322247f09e86ce9303f2d3af62f5915dc9131512edf5de0f7a69fa` | `21cc8864742a37949ee6c9931b0b1dee9abeece4d5a0ce8fcd6b03d15a116352` |
| `demo-monitor.glb` | [24 inch desktop monitor](https://www.innerscene.com/tools/library/3d-parts/desktop-monitor-24-inch-326dfa17) | `332b9242c5fd4024cfcc732dcfba231117e361ce8148f395620eef120fae33c9` | `a10aa5abb6a4735f93bbb2c191086ba370b48cecb006eee15b78b4d3e7ee7138` |

Save the downloads as `sam.glb`, `maya.glb` and `monitor.glb`. Run `scripts/walk-game/demo-models.py` with Pillow 12.1.0 to resize textures, preserve alpha, remove the phone props, and keep the four player clips used by the game. Use glTF Transform 4.2.1 to simplify each repacked humanoid with `simplify INPUT OUTPUT --ratio 0.30 --error 0.009 --lock-border true`. The monitor keeps its original geometry with a game emissive material. All three are local assets served from the game host.

The gait uses the source clips' published travel speeds of 1.3, 1.7 and 2.8 metres per second. [Relaxed walk](https://www.innerscene.com/tools/library/3d-parts/relaxed-walk-sam-3d-person-animated-732f1206) · [Brisk walk](https://www.innerscene.com/tools/library/3d-parts/brisk-walk-sam-3d-person-animated-bed03fa4) · [Jog](https://www.innerscene.com/tools/library/3d-parts/jog-sam-3d-person-animated-c738263f)
