# Migration Guide

## 0.5 → 0.6

0.6 makes the crate's components work with [BSN](https://docs.rs/bevy/0.20/bevy/scene/index.html), Bevy's scene
notation (`bsn!` / `bsn_list!`). The Bevy version is still 0.20.

### `CameraFollow::target` is now `Entity` instead of `Option<Entity>`

This lets BSN scenes set the target with a named entity reference: `CameraFollow { target: #Player }`.

`CameraFollow` no longer implements `Default` (a follow component without a target has no meaning). In BSN, a
scene that adds `CameraFollow` without setting `target` fails to spawn.

| 0.5 | 0.6 |
|:----|:----|
| `follow.target = Some(entity)` | `follow.target = entity` |
| `follow.target = None` (stop following) | `commands.entity(camera).remove::<CameraFollow>()` |
| `if let Some(e) = follow.target { … }` | `let e = follow.target;` |
| `CameraFollow::default()` / `CameraFollow { …, ..default() }` | `CameraFollow::new(entity)` or one of the other constructors |

The constructors (`new`, `fixed`, `proportional`, `pid`, `pid_xyz`, `fixed_translation`,
`proportional_translation`, `pid_translation`) and the `with_*` builders are unchanged.

### Additions (non-breaking)

- `ParallaxLayer`, `ParallaxCamera` and `SpriteFrameUpdate` now implement `Clone` (and `Default`), so they can be used
  and field-patched in `bsn!`:

  ```rust,ignore
  bsn! {
      Camera2d
      ParallaxCamera
      Children [
          ParallaxLayer { path: "sky.png", speed: Vec2::splat(0.9), tile_size: UVec2::new(384, 216), z: -2.0 }
      ]
  }
  ```

  The `ParallaxLayer` builder API (`ParallaxLayer::new(…).with_*(…)`) still works with `commands.spawn` /
  `children![]`.
- `CameraFollow` derives `FromTemplate` (generating `CameraFollowTemplate`).
- `TranslationStrategy` implements `Clone` and `Default`; `RotationStrategy` implements `Clone`.
- Using `bsn!` in your app requires Bevy's `bevy_scene` feature (on by default). The library itself doesn't need it.
