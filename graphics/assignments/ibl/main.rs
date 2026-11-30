// CS116A -- Image-based lighting exercise: the miss case is the light
// =========================================================================
// The whole exercise lives in THREE short functions in this file:
// `environment()`, `tone_map()` and `diffuse()`. Everything else (the window,
// the camera, the ray-sphere test, the .hdr loader) is in src/support.rs.
//
// The lesson: an environment map is a photograph of ALL the light arriving at
// one point, stored by DIRECTION. One function -- "what light comes from
// direction d?" -- is then the background, the reflection in the chrome ball
// AND the light source for the grey ball. Write it once, get all three.
//
//   Stage 1 (given): the environment is a flat grey. Two balls, nothing to see.
//   Stage 2 (TODO):  environment() -- look the photograph up by direction.
//   Stage 3 (TODO):  tone_map()    -- squeeze HDR light into a displayable pixel.
//   Stage 4 (TODO):  diffuse()     -- light the grey ball with the photograph.
//
// The scene is the classic film-set pair: a CHROME ball (left) and a GREY
// ball (right), floating in the environment. Drag the mouse to orbit.
//
// Coordinate convention (matches the lecture decks): right-handed, y-up.
// =========================================================================

mod support;

use macroquad::prelude::*;
// NOTE: Vec3 / vec3() above are the `glam` types, re-exported by macroquad.
// Same API as the `glam` examples in the lecture slides.
#[allow(unused_imports)] // you will want these in Stage 2
use std::f32::consts::{PI, TAU};
use support::*;

const MAX_DEPTH: u32 = 4; // stop following bounces after this many
const CHROME: f32 = 0.9; // fraction of light the chrome ball reflects
#[allow(dead_code)] // used in Stage 4
const GREY: Vec3 = vec3(0.6, 0.6, 0.6); // albedo of the grey (diffuse) ball

// -------------------------------------------------------------------------
// STAGE 2.  What light arrives from direction `dir`?
//
// `dir` is a unit vector pointing AWAY from the scene, out into the world.
// `map` is an equirectangular ("lat-long") photograph: the full sphere of
// directions unrolled into a 2:1 image, like a world map.
//
//   u (0..1, left to right) = the angle AROUND the y axis (longitude)
//   v (0..1, top to bottom) = the angle DOWN from straight up (latitude)
//
//        v=0  +----------------------------------+   straight up (+y)
//             |                                  |
//      v=0.5  |+z      -x       -z       +x    +z|   the horizon
//             |                                  |
//        v=1  +----------------------------------+   straight down (-y)
//            u=0      0.25      0.5      0.75    1
//
// The MIDDLE of the picture (u = 0.5) is straight ahead, -z; u grows toward
// +x, on your right; the left and right edges meet behind you, at +z.
// `map.sample(u, v)` returns the (HDR, linear) color stored at (u, v).
// -------------------------------------------------------------------------
// (Stage 1, the starter, doesn't use its arguments yet -- that's fine, your
//  code will. This keeps the starter warning-free.)
#[allow(unused_variables)]
fn environment(dir: Vec3, map: &EnvMap) -> Vec3 {
    // ================= STAGE 1 (given): A FLAT GREY WORLD ================
    // Every direction returns the same light, so the chrome ball has nothing
    // to reflect: it is just a slightly darker disc.
    // vec3(0.5, 0.5, 0.5)

    // ============== STAGE 2 (TODO): LOOK UP THE PHOTOGRAPH ===============
    // Replace the grey above with a lookup into `map`:
    //   1. u from the angle of dir around the y axis, measured from -z
    //      toward +x: atan2(dir.x, -dir.z). atan2 gives -PI..PI; divide by
    //      TAU (= 2 PI) and add 0.5 to get 0..1.
    //   2. v from the angle between dir and +y. acos gives 0..PI; divide by PI.
    //   3. return map.sample(u, v)
    // Press G for the TEST MAP to check your work: every label in the
    // BACKGROUND must read correctly, sit inside its green ring, and "UP"
    // must be overhead. (Labels seen IN the chrome ball are mirrored -- it is
    // a mirror.) Backwards text = a wrong sign inside atan2. Solid magenta =
    // your u or v is NaN (acos of a number a hair outside -1..1?).
    let u = 0.5 + (dir.x.atan2(-dir.z)) / TAU;
    let v = dir.y.acos() / PI;
    map.sample(u, v)
}

// -------------------------------------------------------------------------
// STAGE 3.  Turn a ray-traced color into a pixel.
//
// `color` is linear light and it is NOT limited to 0..1: the sun in this
// photograph is over 2000. A monitor shows 0..1. `exposure` is
// a brightness multiplier you control with the Up/Down keys (one press = half
// a stop; a full stop doubles the light).
// -------------------------------------------------------------------------
#[allow(unused_variables)]
fn tone_map(color: Vec3, exposure: f32) -> Vec3 {
    // ============== STAGE 1 (given): JUST CLIP IT ========================
    // Return the color untouched; the display code clips anything above 1 to
    // white. The shadows come out too dark and the sunset sky clips to a flat
    // white patch.
    // color

    // ============== STAGE 3 (TODO): EXPOSE, COMPRESS, ENCODE =============
    // Replace the line above with three steps:
    //   1. Exposure:  c = color * exposure
    //   2. Reinhard:  c = c / (1 + c)   -- maps 0..infinity into 0..1, so
    //                 bright things stay bright but keep their color
    //                 (glam does this per channel: c / (Vec3::ONE + c))
    //   3. Gamma:     c = c ^ (1 / 2.2) -- the monitor's encoding
    //                 (c.powf(1.0 / 2.2))
    // Then try the Up/Down keys: detail in the sky and detail in the shadows
    // are both in the data. Only the display was throwing them away.
    let mut c = color * exposure;
    c /= Vec3::ONE + c;
    c.powf(1.0 / 2.2)
}

// -------------------------------------------------------------------------
// GIVEN -- read it, don't edit it. This is the whole ray tracer.
//
// The line to notice is the MISS case. In your own ray tracer a ray that hits
// nothing returns a background color. Here it returns environment(): the
// photograph. Because reflected rays and diffuse rays end in the same miss
// case, the photograph automatically shows up in the chrome ball and lights
// the grey one.
// -------------------------------------------------------------------------
fn trace(ray: &Ray, scene: &Scene, rng: &mut Rng, depth: u32) -> Vec3 {
    if depth > MAX_DEPTH {
        return Vec3::ZERO;
    }
    match scene.hit(ray) {
        // MISS: the ray escapes into the world. The image is the light.
        None => environment(ray.dir, &scene.map),
        Some(hit) => match hit.material {
            // Chrome: follow the mirror direction, exactly as in the
            // Ray Tracing lecture.
            Surface::Mirror => {
                let bounce = Ray::new(hit.p, reflect(ray.dir, hit.n));
                CHROME * trace(&bounce, scene, rng, depth + 1)
            }
            Surface::Diffuse => diffuse(&hit, scene, rng, depth),
        },
    }
}

// -------------------------------------------------------------------------
// STAGE 4.  Light the grey ball with the photograph -- no point lights.
//
// A diffuse surface collects light from the whole hemisphere above it. We
// can't add up every direction, so we SAMPLE: pick one random direction, see
// what light comes from there, and let the display average many frames.
//
// `cosine_direction(hit.n, rng)` (in support.rs) returns a random unit
// direction in the hemisphere around the normal, chosen more often near the
// normal than near the horizon -- in exactly the proportion of Lambert's
// cosine. That is why NO cos(theta) and NO pi appear below: the way we pick
// the direction already accounts for them.
// -------------------------------------------------------------------------
#[allow(unused_variables)]
fn diffuse(hit: &Hit, scene: &Scene, rng: &mut Rng, depth: u32) -> Vec3 {
    // ================= STAGE 1 (given): NO LIGHT =========================
    // There are no lights in this scene, so the grey ball is black.
    // Vec3::ZERO

    // ============ STAGE 4 (TODO): SAMPLE THE ENVIRONMENT =================
    // Replace the black above:
    //   1. Pick a direction:  cosine_direction(hit.n, rng)
    //   2. Trace a new ray from hit.p in that direction, at depth + 1.
    //      (If it misses everything, trace() returns the photograph.)
    //   3. Multiply what comes back by the ball's color, GREY.
    // Watch the "samples" counter: at 1 the ball is pure noise, by a few
    // hundred it is smooth. Then orbit the camera and compare the side of
    // the ball that faces the sunset with the side that faces away. Nobody
    // placed a light. The photograph did it.
    let dir = cosine_direction(hit.n, rng);
    let bounce = Ray::new(hit.p, dir);
    GREY * trace(&bounce, scene, rng, depth + 1)
}

// -------------------------------------------------------------------------
// Everything else is window/camera/drawing plumbing in src/support.rs --
// no need to edit it.
// -------------------------------------------------------------------------

#[macroquad::main(window_conf)]
async fn main() {
    run(trace, tone_map).await;
}
