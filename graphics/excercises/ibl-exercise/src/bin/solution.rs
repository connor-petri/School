// CS116A -- Image-based lighting exercise: REFERENCE SOLUTION
// =========================================================================
// INSTRUCTOR COPY. Delete this file (src/bin/solution.rs) before handing the
// exercise out; nothing else refers to it.
//
//     cargo run --bin solution
//
// The same four functions as src/main.rs with all three TODO stages filled
// in. The plumbing is shared (src/support.rs).
// =========================================================================

#[path = "../support.rs"]
mod support;

use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};
use support::*;

const MAX_DEPTH: u32 = 4;
const CHROME: f32 = 0.9;
const GREY: Vec3 = vec3(0.6, 0.6, 0.6);

// STAGE 2: direction -> (u, v) -> photograph.
fn environment(dir: Vec3, map: &EnvMap) -> Vec3 {
    // Longitude: the angle around the y axis, measured from -z (straight
    // ahead, the middle of the picture) toward +x (to the right), so that
    // -PI..PI -> 0..1 runs left to right. We look at this sphere from the
    // INSIDE, so it turns the opposite way from texturing a globe.
    let u = dir.x.atan2(-dir.z) / TAU + 0.5;
    // Latitude: the angle down from +y, 0..PI -> 0..1. The clamp guards
    // against dir.y = 1.0000001, whose acos is NaN.
    let v = dir.y.clamp(-1.0, 1.0).acos() / PI;
    map.sample(u, v)
}

// STAGE 3: exposure, Reinhard, gamma.
fn tone_map(color: Vec3, exposure: f32) -> Vec3 {
    let c = color * exposure;
    let c = c / (Vec3::ONE + c);
    c.powf(1.0 / 2.2)
}

// GIVEN (identical to main.rs).
fn trace(ray: &Ray, scene: &Scene, rng: &mut Rng, depth: u32) -> Vec3 {
    if depth > MAX_DEPTH {
        return Vec3::ZERO;
    }
    match scene.hit(ray) {
        None => environment(ray.dir, &scene.map),
        Some(hit) => match hit.material {
            Surface::Mirror => {
                let bounce = Ray::new(hit.p, reflect(ray.dir, hit.n));
                CHROME * trace(&bounce, scene, rng, depth + 1)
            }
            Surface::Diffuse => diffuse(&hit, scene, rng, depth),
        },
    }
}

// STAGE 4: one cosine-weighted sample of whatever is out there.
fn diffuse(hit: &Hit, scene: &Scene, rng: &mut Rng, depth: u32) -> Vec3 {
    let bounce = Ray::new(hit.p, cosine_direction(hit.n, rng));
    GREY * trace(&bounce, scene, rng, depth + 1)
}

#[macroquad::main(window_conf)]
async fn main() {
    run(trace, tone_map).await;
}
