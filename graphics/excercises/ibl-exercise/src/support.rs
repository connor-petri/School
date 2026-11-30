// CS116A -- Image-based lighting exercise: SUPPORT CODE
// =========================================================================
// Scene/camera/drawing plumbing for the exercise in main.rs -- no need to
// edit it. It is plain code, though, and worth a read once you are done:
//
//   EnvMap            the .hdr photograph + a bilinear lookup
//   Ray, Hit, Scene   two spheres and the ray-sphere test from the
//                     Intersections lecture
//   Rng, cosine_direction   random numbers and a random hemisphere direction
//   run()             the window: orbit camera, one ray per pixel per frame,
//                     a running average of the frames, and the HUD
//
// Coordinate convention (matches the lecture decks): right-handed, y-up.
// =========================================================================

// The starter main.rs does not call everything in here yet (your code will).
#![allow(dead_code)]

use macroquad::prelude::*;
use std::f32::consts::TAU;

// The photograph. Swap in any equirectangular Radiance .hdr file (Poly Haven
// has hundreds, free) and rebuild.
const ENV_FILE: &[u8] = include_bytes!("../assets/venice_sunset_1k.hdr");

// The picture is ray traced at this size and stretched to fit the window.
const RENDER_W: usize = 480;
const RENDER_H: usize = 320;
const FOV_Y_DEGREES: f32 = 40.0;
// Frames averaged before we stop tracing (and let the laptop fan rest).
const MAX_SAMPLES: u32 = 1024;
// FIREFLY CLAMP (toggle with C). The sun is a handful of texels thousands of
// times brighter than everything around them. A diffuse ray finds one of them
// by pure luck, about once in ten thousand tries, and that one sample leaves a
// white speck -- a "firefly" -- that takes thousands more frames to average
// away. Real renderers fix this by AIMING rays at the bright texels
// (importance sampling). We do the cheap thing: no single sample may be
// brighter than this. In the Venice map those texels carry only about 2% of
// the light, so little is lost; in a noon-sun map it would be half the light.
const FIREFLY_CLAMP: f32 = 20.0;

/// The signature of `trace()` in main.rs.
pub type TraceFn = fn(&Ray, &Scene, &mut Rng, u32) -> Vec3;
/// The signature of `tone_map()` in main.rs.
pub type ToneMapFn = fn(Vec3, f32) -> Vec3;

// -------------------------------------------------------------------------
// The environment map
// -------------------------------------------------------------------------

/// An equirectangular image of linear, high-dynamic-range RGB values.
/// Row 0 is the top of the image (straight up).
pub struct EnvMap {
    width: usize,
    height: usize,
    pixels: Vec<Vec3>,
}

impl EnvMap {
    /// The color at (u, v), both 0..1, with v = 0 at the TOP of the image.
    /// Blends the four closest texels (bilinear, as in the Texture lecture);
    /// u wraps around (it is an angle), v is clamped (the poles don't wrap).
    pub fn sample(&self, u: f32, v: f32) -> Vec3 {
        // A NaN would otherwise turn into a harmless-looking texel 0.
        // Paint it loud instead, so the bug is impossible to miss.
        if !u.is_finite() || !v.is_finite() {
            return vec3(1.0, 0.0, 1.0);
        }
        let x = u.rem_euclid(1.0) * self.width as f32 - 0.5;
        let y = v.clamp(0.0, 1.0) * self.height as f32 - 0.5;
        let (x0, y0) = (x.floor(), y.floor());
        let (fx, fy) = (x - x0, y - y0);
        let top = self
            .texel(x0 as i64, y0 as i64)
            .lerp(self.texel(x0 as i64 + 1, y0 as i64), fx);
        let bottom = self
            .texel(x0 as i64, y0 as i64 + 1)
            .lerp(self.texel(x0 as i64 + 1, y0 as i64 + 1), fx);
        top.lerp(bottom, fy)
    }

    fn texel(&self, x: i64, y: i64) -> Vec3 {
        let x = x.rem_euclid(self.width as i64) as usize;
        let y = y.clamp(0, self.height as i64 - 1) as usize;
        self.pixels[y * self.width + x]
    }

    /// Decode a Radiance .hdr file (already in memory).
    fn from_hdr(bytes: &[u8]) -> EnvMap {
        let decoder = image::codecs::hdr::HdrDecoder::new(std::io::Cursor::new(bytes))
            .expect("the environment map is not a Radiance .hdr file");
        let meta = decoder.metadata();
        let pixels = decoder
            .read_image_hdr()
            .expect("could not decode the environment map")
            .iter()
            .map(|p| vec3(p.0[0], p.0[1], p.0[2]))
            .collect();
        EnvMap {
            width: meta.width as usize,
            height: meta.height as usize,
            pixels,
        }
    }

    /// The TEST MAP (press G): a labelled grid in place of the photograph, so
    /// a wrong lookup is obvious. Sky-blue above the horizon, earth-brown
    /// below, a grid line every 30 degrees, and the name of each axis painted
    /// where that axis points.
    fn test_pattern() -> EnvMap {
        let (width, height) = (1024usize, 512usize);
        let mut pixels = vec![Vec3::ZERO; width * height];
        for y in 0..height {
            for x in 0..width {
                let u = (x as f32 + 0.5) / width as f32;
                let v = (y as f32 + 0.5) / height as f32;
                // 12 x 6 cells of 30 degrees, shaded as a checkerboard.
                let (cu, cv) = (u * 12.0, v * 6.0);
                let dark = (cu.floor() + cv.floor()) as i32 % 2 == 0;
                let mut c = if v < 0.5 {
                    vec3(0.30, 0.50, 0.80) // above the horizon
                } else {
                    vec3(0.42, 0.32, 0.22) // below it
                };
                if dark {
                    c *= 0.8;
                }
                // Grid lines on the cell edges; a heavier one for the horizon.
                let edge = (cu - cu.round()).abs().min((cv - cv.round()).abs());
                if edge < 0.02 {
                    c = vec3(0.85, 0.85, 0.85);
                }
                if (v - 0.5).abs() < 0.008 {
                    c = vec3(1.0, 0.9, 0.3);
                }
                pixels[y * width + x] = c;
            }
        }
        let mut map = EnvMap {
            width,
            height,
            pixels,
        };
        // The four horizontal axes, on the horizon, where the lookup in
        // main.rs is supposed to find them.
        let red = vec3(1.0, 0.45, 0.4);
        let blue = vec3(0.5, 0.7, 1.0);
        map.label("+Z", 0.0, 0.5, 2, 2, blue);
        map.label("-X", 0.25, 0.5, 2, 2, red);
        map.label("-Z", 0.5, 0.5, 2, 2, blue);
        map.label("+X", 0.75, 0.5, 2, 2, red);
        // UP and DOWN, 15 degrees above and below the horizon, between the
        // axes -- so some label is in view whichever way the camera faces.
        let green = vec3(0.6, 1.0, 0.6);
        for i in 0..4 {
            let u = 0.125 + 0.25 * i as f32;
            map.label("UP", u, 0.5 - 15.0 / 180.0, 2, 2, green);
            map.label("DOWN", u, 0.5 + 15.0 / 180.0, 2, 2, green);
        }
        map
    }

    /// Paint `text` centered on (u, v) on a dark plaque. Each font dot is a
    /// block of sx by sy texels.
    fn label(&mut self, text: &str, u: f32, v: f32, sx: usize, sy: usize, color: Vec3) {
        let text_w = (text.len() * 6 - 1) * sx;
        let text_h = 7 * sy;
        let left = (u * self.width as f32) as i64 - text_w as i64 / 2;
        let top = (v * self.height as f32) as i64 - text_h as i64 / 2;
        let margin = 2 * sx.max(sy) as i64;
        for y in -margin..text_h as i64 + margin {
            for x in -margin..text_w as i64 + margin {
                self.put(left + x, top + y, vec3(0.03, 0.03, 0.04));
            }
        }
        for (i, ch) in text.chars().enumerate() {
            let rows = glyph(ch);
            for (gy, row) in rows.iter().enumerate() {
                for gx in 0..5 {
                    if row & (0b10000 >> gx) == 0 {
                        continue;
                    }
                    for y in 0..sy {
                        for x in 0..sx {
                            self.put(
                                left + ((i * 6 + gx) * sx + x) as i64,
                                top + (gy * sy + y) as i64,
                                color,
                            );
                        }
                    }
                }
            }
        }
    }

    fn put(&mut self, x: i64, y: i64, color: Vec3) {
        let x = x.rem_euclid(self.width as i64) as usize; // wrap around the seam
        if y >= 0 && (y as usize) < self.height {
            self.pixels[y as usize * self.width + x] = color;
        }
    }
}

/// A 5x7 dot-matrix font with just the letters the test map needs.
/// One u8 per row, the 5 low bits are the dots, left to right.
fn glyph(ch: char) -> [u8; 7] {
    match ch {
        '+' => [
            0b00000, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000,
        ],
        '-' => [
            0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000,
        ],
        'X' => [
            0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001,
        ],
        'Z' => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111,
        ],
        'U' => [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'P' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000,
        ],
        'D' => [
            0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110,
        ],
        'O' => [
            0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'W' => [
            0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001,
        ],
        'N' => [
            0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001,
        ],
        _ => [0; 7],
    }
}

// -------------------------------------------------------------------------
// Rays and the scene
// -------------------------------------------------------------------------

pub struct Ray {
    pub origin: Vec3,
    pub dir: Vec3, // always unit length
}

impl Ray {
    pub fn new(origin: Vec3, dir: Vec3) -> Ray {
        Ray {
            origin,
            dir: dir.normalize(),
        }
    }
}

#[derive(Clone, Copy)]
pub enum Surface {
    Mirror,
    Diffuse,
}

/// Where a ray met a surface.
pub struct Hit {
    /// The hit point, already nudged a hair off the surface along the normal
    /// so a new ray started here does not hit the same surface again (the
    /// shadow-acne fix from the Shadows lecture).
    pub p: Vec3,
    /// Unit surface normal, pointing out of the ball.
    pub n: Vec3,
    pub material: Surface,
}

struct Sphere {
    center: Vec3,
    radius: f32,
    material: Surface,
}

pub struct Scene {
    /// The environment: the photograph, or the test map while G is on.
    pub map: EnvMap,
    spheres: Vec<Sphere>,
}

impl Scene {
    /// The closest sphere the ray hits, if any.
    pub fn hit(&self, ray: &Ray) -> Option<Hit> {
        let mut closest: Option<(f32, &Sphere)> = None;
        for sphere in &self.spheres {
            // |o + t d - c|^2 = r^2 with |d| = 1:  t^2 + 2 b t + c = 0
            let oc = ray.origin - sphere.center;
            let b = oc.dot(ray.dir);
            let c = oc.length_squared() - sphere.radius * sphere.radius;
            let disc = b * b - c;
            if disc < 0.0 {
                continue;
            }
            let t = -b - disc.sqrt(); // the nearer root
            if t > 0.0 && closest.map_or(true, |(best, _)| t < best) {
                closest = Some((t, sphere));
            }
        }
        closest.map(|(t, sphere)| {
            let p = ray.origin + t * ray.dir;
            let n = (p - sphere.center) / sphere.radius;
            Hit {
                p: p + 1e-3 * n,
                n,
                material: sphere.material,
            }
        })
    }
}

/// The mirror direction: `d` arriving, bounced off a surface with normal `n`.
pub fn reflect(d: Vec3, n: Vec3) -> Vec3 {
    d - 2.0 * d.dot(n) * n
}

// -------------------------------------------------------------------------
// Random numbers
// -------------------------------------------------------------------------

/// A tiny random number generator (xorshift). Not for cryptography -- but
/// fast, and good enough to scatter rays.
pub struct Rng(u32);

impl Rng {
    pub fn new(seed: u32) -> Rng {
        // Scramble the seed so that seeds 1, 2, 3... start far apart.
        Rng(seed.wrapping_mul(0x9E37_79B9) | 1)
    }

    /// A uniform random number in 0..1 (never exactly 1).
    pub fn next_f32(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }
}

/// A random unit direction in the hemisphere around the unit normal `n`,
/// picked with probability proportional to cos(theta), the angle from the
/// normal: directions near the normal come up often, directions near the
/// horizon rarely. (Recipe: pick a point uniformly on a disc, then lift it
/// straight up onto the hemisphere.)
pub fn cosine_direction(n: Vec3, rng: &mut Rng) -> Vec3 {
    let angle = TAU * rng.next_f32();
    let r2 = rng.next_f32();
    let r = r2.sqrt();
    // Two unit vectors perpendicular to n and to each other.
    let helper = if n.x.abs() < 0.9 { Vec3::X } else { Vec3::Y };
    let tangent = n.cross(helper).normalize();
    let bitangent = n.cross(tangent);
    (r * angle.cos()) * tangent + (r * angle.sin()) * bitangent + (1.0 - r2).sqrt() * n
}

// -------------------------------------------------------------------------
// The window
// -------------------------------------------------------------------------

pub fn window_conf() -> Conf {
    Conf {
        window_title: "CS116A -- Image-Based Lighting".to_owned(),
        window_width: 960,
        window_height: 640,
        // miniquad's X11 backend cannot leave fullscreen (set_fullscreen(false)
        // is a no-op there), so prefer Wayland where the F toggle works both ways.
        platform: miniquad::conf::Platform {
            linux_backend: miniquad::conf::LinuxBackend::WaylandWithX11Fallback,
            ..Default::default()
        },
        ..Default::default()
    }
}

/// An orbit camera: it sits on a sphere around the origin and looks at it.
struct OrbitCamera {
    yaw: f32,      // radians around the y axis; 0 = on the +z axis
    pitch: f32,    // radians above the ground plane
    distance: f32, // from the origin
}

/// The camera's position and its three unit axes.
struct CameraFrame {
    eye: Vec3,
    right: Vec3,
    up: Vec3,
    forward: Vec3,
    // Half the view-plane size at distance 1 along `forward`.
    half_w: f32,
    half_h: f32,
}

impl OrbitCamera {
    fn frame(&self) -> CameraFrame {
        let eye = self.distance
            * vec3(
                self.pitch.cos() * self.yaw.sin(),
                self.pitch.sin(),
                self.pitch.cos() * self.yaw.cos(),
            );
        let forward = (-eye).normalize();
        let right = forward.cross(Vec3::Y).normalize();
        let up = right.cross(forward);
        let half_h = (FOV_Y_DEGREES.to_radians() / 2.0).tan();
        CameraFrame {
            eye,
            right,
            up,
            forward,
            half_w: half_h * RENDER_W as f32 / RENDER_H as f32,
            half_h,
        }
    }
}

impl CameraFrame {
    /// The ray through render-pixel coordinates (x, y), y down.
    fn ray(&self, x: f32, y: f32) -> Ray {
        let sx = (2.0 * x / RENDER_W as f32 - 1.0) * self.half_w;
        let sy = (1.0 - 2.0 * y / RENDER_H as f32) * self.half_h;
        Ray::new(self.eye, self.forward + sx * self.right + sy * self.up)
    }

    /// Where a DIRECTION (a point infinitely far away) lands in the picture,
    /// as fractions 0..1 of its width and height. None if it is behind us.
    fn project_direction(&self, d: Vec3) -> Option<(f32, f32)> {
        let depth = d.dot(self.forward);
        if depth < 0.05 {
            return None;
        }
        let sx = d.dot(self.right) / depth / self.half_w;
        let sy = d.dot(self.up) / depth / self.half_h;
        Some(((sx + 1.0) / 2.0, (1.0 - sy) / 2.0))
    }
}

/// Open the window and run the exercise: ray trace with `trace`, display
/// with `tone_map`. Never returns.
pub async fn run(trace: TraceFn, tone_map: ToneMapFn) {
    let mut scene = Scene {
        map: EnvMap::from_hdr(ENV_FILE),
        spheres: vec![
            Sphere {
                center: vec3(-1.15, 0.0, 0.0),
                radius: 1.0,
                material: Surface::Mirror,
            },
            Sphere {
                center: vec3(1.15, 0.0, 0.0),
                radius: 1.0,
                material: Surface::Diffuse,
            },
        ],
    };
    // Whichever of (photograph, test map) is NOT currently in scene.map.
    let mut other_map = EnvMap::test_pattern();
    let mut show_test_map = false;

    let mut camera = OrbitCamera {
        yaw: -0.6,
        pitch: 0.12,
        distance: 6.5,
    };
    let mut exposure_stops: f32 = 0.0;
    let mut fullscreen = false;
    let mut firefly_clamp = true;
    let mut last_mouse = mouse_position();

    // The running SUM of every frame traced since the camera last moved, in
    // linear light, and how many frames are in it. The picture on screen is
    // tone_map(sum / samples): average first, tone map last.
    let mut sum = vec![Vec3::ZERO; RENDER_W * RENDER_H];
    let mut samples: u32 = 0;
    let mut frame_number: u32 = 0;

    let mut picture = Image::gen_image_color(RENDER_W as u16, RENDER_H as u16, BLACK);
    let texture = Texture2D::from_image(&picture);
    texture.set_filter(FilterMode::Linear);

    loop {
        // --- input ------------------------------------------------------
        let mut restart = false;
        let mouse = mouse_position();
        if is_mouse_button_down(MouseButton::Left) {
            let (dx, dy) = (mouse.0 - last_mouse.0, mouse.1 - last_mouse.1);
            if dx != 0.0 || dy != 0.0 {
                camera.yaw -= dx * 0.006;
                camera.pitch = (camera.pitch + dy * 0.006).clamp(-1.5, 1.5);
                restart = true;
            }
        }
        last_mouse = mouse;
        let wheel = mouse_wheel().1;
        if wheel != 0.0 {
            camera.distance =
                (camera.distance * if wheel > 0.0 { 0.9 } else { 1.1 }).clamp(3.0, 20.0);
            restart = true;
        }
        if is_key_pressed(KeyCode::G) {
            show_test_map = !show_test_map;
            std::mem::swap(&mut scene.map, &mut other_map);
            restart = true;
        }
        // Exposure does NOT restart the average: it is applied afterwards.
        if is_key_pressed(KeyCode::Up) {
            exposure_stops += 0.5;
        }
        if is_key_pressed(KeyCode::Down) {
            exposure_stops -= 0.5;
        }
        if is_key_pressed(KeyCode::C) {
            firefly_clamp = !firefly_clamp;
            restart = true;
        }
        if is_key_pressed(KeyCode::F) {
            fullscreen = !fullscreen;
            set_fullscreen(fullscreen);
        }
        if restart {
            sum.fill(Vec3::ZERO);
            samples = 0;
        }

        // --- ray trace one more sample per pixel -----------------------
        let view = camera.frame();
        if samples < MAX_SAMPLES {
            frame_number = frame_number.wrapping_add(1);
            let mut rng = Rng::new(frame_number);
            for y in 0..RENDER_H {
                for x in 0..RENDER_W {
                    // The first sample goes through the pixel center; later
                    // ones land anywhere in the pixel, which anti-aliases
                    // the edges as the average builds up.
                    let (jx, jy) = if samples == 0 {
                        (0.5, 0.5)
                    } else {
                        (rng.next_f32(), rng.next_f32())
                    };
                    let ray = view.ray(x as f32 + jx, y as f32 + jy);
                    let mut sample = trace(&ray, &scene, &mut rng, 0);
                    if firefly_clamp {
                        sample = sample.min(Vec3::splat(FIREFLY_CLAMP));
                    }
                    sum[y * RENDER_W + x] += sample;
                }
            }
            samples += 1;
        }

        // --- average, tone map, display --------------------------------
        let exposure = 2.0_f32.powf(exposure_stops);
        for (i, total) in sum.iter().enumerate() {
            let mut c = tone_map(*total / samples as f32, exposure);
            if !c.is_finite() {
                c = vec3(1.0, 0.0, 1.0); // NaN or infinity: paint it magenta
            }
            let c = c.clamp(Vec3::ZERO, Vec3::ONE) * 255.0;
            picture.bytes[i * 4] = c.x as u8;
            picture.bytes[i * 4 + 1] = c.y as u8;
            picture.bytes[i * 4 + 2] = c.z as u8;
        }
        texture.update(&picture);

        clear_background(BLACK);
        // Fit the picture in the window without stretching it.
        let scale = (screen_width() / RENDER_W as f32).min(screen_height() / RENDER_H as f32);
        let (w, h) = (RENDER_W as f32 * scale, RENDER_H as f32 * scale);
        let (left, top) = ((screen_width() - w) / 2.0, (screen_height() - h) / 2.0);
        draw_texture_ex(
            &texture,
            left,
            top,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(w, h)),
                ..Default::default()
            },
        );

        // Guide: a ring where each axis direction REALLY is on screen,
        // computed from the camera alone (not from the lookup in main.rs).
        // With a correct lookup each test-map label sits inside its ring.
        if show_test_map {
            let axes = [
                ("+x", Vec3::X),
                ("-x", Vec3::NEG_X),
                ("+z", Vec3::Z),
                ("-z", Vec3::NEG_Z),
                ("up", Vec3::Y),
                ("down", Vec3::NEG_Y),
            ];
            let ring = Color::from_rgba(120, 255, 120, 255);
            for (name, axis) in axes {
                if let Some((fx, fy)) = view.project_direction(axis) {
                    let (cx, cy) = (left + fx * w, top + fy * h);
                    draw_circle_lines(cx, cy, 0.13 * h, 2.0, ring);
                    draw_text(name, cx - 0.13 * h, cy - 0.14 * h, 20.0, ring);
                }
            }
        }

        draw_hud(samples, exposure_stops, show_test_map, firefly_clamp);
        next_frame().await;
    }
}

/// On-screen instructions and the live numbers.
fn draw_hud(samples: u32, exposure_stops: f32, show_test_map: bool, firefly_clamp: bool) {
    let white = Color::from_rgba(235, 238, 245, 255);
    let dim = Color::from_rgba(190, 196, 208, 255);
    let backing = Color::from_rgba(0, 0, 0, 150);
    let (w, h) = (screen_width(), screen_height());

    draw_rectangle(0.0, 0.0, w, 84.0, backing);
    draw_text(
        "CS116A -- Image-based lighting: the miss case is the light",
        16.0,
        28.0,
        26.0,
        white,
    );
    draw_text(
        "Edit src/main.rs:  Stage 2 = environment()  ->  Stage 3 = tone_map()  ->  Stage 4 = diffuse()",
        16.0,
        52.0,
        18.0,
        dim,
    );
    draw_text(
        &format!(
            "samples averaged: {samples:4}     exposure: {exposure_stops:+.1} stops     map: {}",
            if show_test_map {
                "TEST (labels must read correctly and sit in their rings)"
            } else {
                "photograph"
            }
        ),
        16.0,
        74.0,
        18.0,
        white,
    );

    // Controls, bottom-left.
    draw_rectangle(0.0, h - 34.0, w, 34.0, backing);
    draw_text(
        &format!(
            "[drag] orbit   [scroll] zoom   [Up/Down] exposure   [G] test map   [C] firefly clamp: {}",
            if firefly_clamp { "on" } else { "off" }
        ),
        16.0,
        h - 12.0,
        20.0,
        dim,
    );
}
