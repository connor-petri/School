# The Miss Case Is the Light — an image-based lighting exercise

An interactive demo (Rust + [macroquad](https://macroquad.rs) +
[glam](https://crates.io/crates/glam)) for the image-based lighting lesson:
one function, *"what light arrives from direction d?"*, is the **background**,
the **reflection** and the **light source** all at once.

![The finished exercise: a chrome ball and a grey ball lit only by a photograph of Venice at sunset.](goal.png)

## Run it

```sh
cargo run
```

A window opens with the classic film-set pair, a **chrome ball** and a **grey
ball**, floating in a flat grey world. It is a small CPU ray tracer: one ray
per pixel per frame, and the frames are averaged while the camera is still.

Controls: **drag** orbit · **scroll** zoom · **Up/Down** exposure ·
**G** test map · **C** firefly clamp · **F** fullscreen.

## Your task

Three short functions in `src/main.rs`. A fourth, `trace()`, is given: read
it first, it is the whole ray tracer, and its **miss case** calls your
`environment()`.

| Stage | Goal | Function | What you write |
| --- | --- | --- | --- |
| 1 | Two balls in a grey world *(given)* | | |
| 2 | Look the photograph up by direction | `environment()` | direction → `(u, v)` → `map.sample(u, v)` |
| 3 | Make HDR light displayable | `tone_map()` | exposure, Reinhard, gamma |
| 4 | Light the grey ball with the photograph | `diffuse()` | one random ray into the hemisphere |

**Stage 2** is the whole point. The map is an equirectangular photograph: `u`
is the angle around the y axis, `v` is the angle down from straight up. Get
the three lines right and the background appears *and* the chrome ball
reflects it, because the camera ray that misses and the mirror ray that
misses end in the same function.

Check it with the **test map** (press **G**): a labelled grid replaces the
photograph, and a green ring marks where each axis really is on screen.

- Every label in the **background** reads correctly and sits in its ring.
  (Labels seen *in the chrome ball* are backwards. It is a mirror.)
- `UP` is above the horizon, `DOWN` below.
- Backwards text in the background means a wrong sign inside `atan2`.
- Solid magenta means `u` or `v` is NaN.

**Stage 3.** The photograph stores real light levels: the sun is over 2000,
the shadows under 0.1, and a monitor shows 0 to 1. Without tone mapping the
sunset sky clips to flat white and the shadows are too dark. Multiply by the
exposure, compress with Reinhard `c / (1 + c)`, then apply gamma. Now press
**Up/Down**: the detail was in the data all along.

**Stage 4.** There are no lights in this scene, so the grey ball is black.
Send one random ray from the hit point into the hemisphere around the normal
(`cosine_direction` picks it for you), `trace()` it, and tint the result
grey. One sample is pure noise; watch the *samples* counter climb and the
noise average away. Then orbit the camera and compare the side of the ball
that faces the sunset with the side that faces away.

### Extensions

- **Fireflies.** Press **C** to switch the firefly clamp off and watch white
  specks appear on the grey ball. Each one is a single lucky ray that found
  the sun. Read the note on `FIREFLY_CLAMP` in `src/support.rs`: why do the
  specks take so long to fade, and what would a real renderer do instead?
- **Turn the world.** Add an angle to `u` in `environment()` to rotate the
  photograph around the y axis, and put the sun where you want it.
- **A different world.** Download another `.hdr` from
  [Poly Haven](https://polyhaven.com/hdris) (1k is plenty), point `ENV_FILE`
  in `src/support.rs` at it, and rebuild.
- **Colored chrome.** Make the chrome ball gold: tint the mirror bounce in
  `trace()` with a color instead of the plain `CHROME` factor.

## Convention

Right-handed, **y-up** (x right, y up, z toward the viewer), the same as the
lecture decks. In the map, `u = 0.5` (the middle of the image) is straight
ahead, **−z**; `u` increases toward **+x** (to the right); the left and right
edges meet behind you at **+z**; `v = 0` is straight up. This is the same
convention as the instructor's `ray` renderer.

This is the *opposite* turning direction from wrapping a texture around a
globe (Texture Mapping lecture), and for a good reason: a globe is seen from
the outside, an environment map from the inside.

## Files

| File | |
| --- | --- |
| `src/main.rs` | the exercise: edit this |
| `src/support.rs` | window, camera, spheres, `.hdr` loader, test map: no need to edit |
| `src/bin/solution.rs` | **instructor only**: the reference answer, `cargo run --bin solution`. Delete before handing the exercise out. |
| `assets/venice_sunset_1k.hdr` | the photograph |

## Credits

`venice_sunset_1k.hdr` is *Venice Sunset* by Greg Zaal, from
[Poly Haven](https://polyhaven.com/a/venice_sunset), CC0 (public domain).
