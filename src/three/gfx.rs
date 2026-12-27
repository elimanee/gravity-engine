//! Drawing in 3D: a lit material (the sun, the sky's light from above and
//! fog in the distance), meshes cut to fit macroquad's draw calls, and
//! simple shapes to build things from.

use macroquad::camera::Camera;
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Comparison, CullFace, Equation, PipelineParams};
use macroquad::models::Vertex;
use macroquad::prelude::*;

/// Most vertices and indices in a draw call (macroquad's default capacity,
/// with room to spare).
const MOST_VERTS: usize = 9000;
const MOST_INDICES: usize = 4800;

/// How shiny a vertex is goes in its normal's `w`: 0 is matt, up to 1 for
/// metal; [`WATER`] is the sea.
pub const WATER: f32 = 2.0;

const VERTEX: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
attribute vec4 normal;

varying vec2 uv;
varying vec4 color;
varying vec3 n;
varying vec3 at;
varying vec3 shade;
varying float shine;

uniform mat4 Model;
uniform mat4 Projection;
uniform mat4 ShadowMat;

void main() {
    vec4 w = Model * vec4(position, 1.0);
    at = w.xyz;
    n = (Model * vec4(normal.xyz, 0.0)).xyz;
    // A little off the surface, on the side the sun is, so that it does
    // not shade itself.
    vec3 away = vec3(ShadowMat[0][2], ShadowMat[1][2], ShadowMat[2][2]);
    vec3 off = n / max(length(n), 0.0001) * (dot(n, away) > 0.0 ? -0.1 : 0.1);
    shade = (ShadowMat * vec4(at + off, 1.0)).xyz * 0.5 + 0.5;
    gl_Position = Projection * w;
    color = color0 / 255.0;
    uv = texcoord;
    shine = normal.w;
}"#;

/// Distances are squared in the fog: they overflow in 16-bit floats 256 m
/// away, so 32-bit ones are asked for wherever there are some.
const PRECISION: &str = r#"#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
"#;

const FRAGMENT: &str = r#"
varying vec2 uv;
varying vec4 color;
varying vec3 n;
varying vec3 at;
varying vec3 shade;
varying float shine;

uniform sampler2D Texture;
uniform sampler2D ShadowMap;
uniform vec3 Sun;
uniform vec3 Eye;
uniform vec4 Fog;
uniform vec4 Light;
uniform vec4 Ground;
uniform vec4 Extra;

const vec3 WARM = vec3(1.0, 0.95, 0.84);

float depth_at(vec2 p) {
    return dot(texture2D(ShadowMap, p), vec4(1.0, 1.0 / 255.0, 1.0 / 65025.0, 1.0 / 16581375.0));
}

// How much of the sun gets here: 0 in the shade, 1 in full light.
float sunlit(float facing) {
    if (Extra.y < 0.5) {
        return 1.0;
    }
    vec2 c = abs(shade.xy - 0.5);
    float edge = max(c.x, c.y);
    if (edge > 0.49 || shade.z > 1.0) {
        return 1.0;
    }
    // Further off where the sun comes in low, over the size of its pixels.
    float bias = 0.0003 + 0.0004 * min(sqrt(1.0 - facing * facing) / max(facing, 0.1), 6.0);
    // The corners first: where they agree, so does what is between.
    float z = shade.z - bias;
    float p = Extra.z;
    float got = step(z, depth_at(shade.xy + vec2(-p, -p))) + step(z, depth_at(shade.xy + vec2(p, -p)))
        + step(z, depth_at(shade.xy + vec2(-p, p))) + step(z, depth_at(shade.xy + vec2(p, p)));
    if (got > 0.5 && got < 3.5) {
        got += step(z, depth_at(shade.xy)) + step(z, depth_at(shade.xy + vec2(p, 0.0)))
            + step(z, depth_at(shade.xy - vec2(p, 0.0))) + step(z, depth_at(shade.xy + vec2(0.0, p)))
            + step(z, depth_at(shade.xy - vec2(0.0, p)));
        got /= 9.0;
    } else {
        got /= 4.0;
    }
    // Fading out where the map ends.
    return mix(got, 1.0, smoothstep(0.38, 0.49, edge));
}

void main() {
    vec4 base = color * texture2D(Texture, uv);
    if (base.a < 0.4) {
        discard;
    }
    vec3 to_eye = Eye - at;
    float d = length(to_eye);
    vec3 v = to_eye / d;
    vec3 nn = normalize(n);
    vec3 lit;
    if (shine > 1.5) {
        // The sea: waves (calmer with the distance), the sky in it at a
        // low angle, the sun glittering.
        float t = Extra.x;
        float calm = 1.0 / (1.0 + d * 0.012);
        vec2 g = vec2(cos(at.x * 0.31 + t * 1.1) + 0.7 * cos(at.x * 0.17 + at.z * 0.29 - t * 0.8),
                      cos(at.z * 0.27 - t * 0.9) + 0.7 * cos(at.x * 0.23 - at.z * 0.19 + t * 1.2));
        g += 0.6 * vec2(cos(at.x * 0.93 - at.z * 0.61 + t * 2.1), cos(at.z * 1.07 + at.x * 0.48 - t * 1.7));
        vec3 wave = normalize(vec3(-g.x * 0.09 * calm, 1.0, -g.y * 0.09 * calm));
        float low = pow(1.0 - max(dot(wave, v), 0.0), 3.0);
        vec3 h = normalize(Sun + v);
        float glint = pow(max(dot(wave, h), 0.0), 220.0) * 1.4 + pow(max(dot(wave, h), 0.0), 30.0) * 0.16;
        lit = base.rgb * (0.82 + 0.5 * (wave.x + wave.z)) + low * 0.5 * (Fog.rgb - base.rgb) + WARM * glint;
    } else {
        // Lit on both sides (thin things are seen from behind; a smooth
        // one's edge is not one's back).
        if (dot(nn, v) < -0.2) {
            nn = -nn;
        }
        float facing = dot(nn, Sun);
        float sun = clamp((facing + 0.12) / 1.12, 0.0, 1.0);
        float open = sun > 0.0 ? sunlit(max(facing, 0.0)) : 0.0;
        // From above the sky's light, from below the ground's.
        vec3 around = mix(Ground.rgb, Light.rgb, nn.y * 0.5 + 0.5);
        lit = base.rgb * (around + WARM * Light.a * sun * open);
        if (shine > 0.01) {
            vec3 h = normalize(Sun + v);
            float rim = pow(1.0 - max(dot(nn, v), 0.0), 3.0);
            lit += WARM * pow(max(dot(nn, h), 0.0), 40.0) * shine * 0.9 * open;
            lit += Fog.rgb * rim * shine * 0.35;
        }
    }
    float f = clamp(1.0 - exp(-d * Fog.a), 0.0, 1.0);
    gl_FragColor = vec4(mix(lit, Fog.rgb, f), base.a);
}"#;

/// Seen from the sun: how far things are, in four bytes.
const DEPTH_FRAGMENT: &str = r#"
varying vec2 uv;
varying vec4 color;

uniform sampler2D Texture;

void main() {
    if (color.a * texture2D(Texture, uv).a < 0.4) {
        discard;
    }
    vec4 e = fract(gl_FragCoord.z * vec4(1.0, 255.0, 65025.0, 16581375.0));
    e -= e.yzww * vec4(1.0 / 255.0, 1.0 / 255.0, 1.0 / 255.0, 0.0);
    gl_FragColor = e;
}"#;

/// Dust, light, soft shadows: see-through, not lit, thinning into the fog.
const SOFT_FRAGMENT: &str = r#"
varying vec2 uv;
varying vec4 color;
varying vec3 at;

uniform sampler2D Texture;
uniform vec3 Eye;
uniform vec4 Fog;

void main() {
    vec4 c = color * texture2D(Texture, uv);
    float f = clamp(1.0 - exp(-length(at - Eye) * Fog.a), 0.0, 1.0);
    gl_FragColor = vec4(c.rgb, c.a * (1.0 - f));
}"#;

/// The lighting of a world.
#[derive(Clone, Copy, Debug)]
pub struct Sky {
    /// Towards the sun (normalised).
    pub sun: Vec3,
    /// The light from the sky, and what the ground sends back up.
    pub ambient: Color,
    pub bounce: Color,
    pub sunlight: f32,
    pub fog: Color,
    /// Fog density (per metre).
    pub haze: f32,
    /// The sky's colour overhead and at the horizon.
    pub top: Color,
    pub horizon: Color,
    pub sea: Color,
}

impl Sky {
    pub const DAY: Sky = Sky {
        sun: Vec3::new(0.45, 0.72, 0.53),
        ambient: Color::new(0.5, 0.56, 0.68, 1.0),
        bounce: Color::new(0.36, 0.36, 0.32, 1.0),
        sunlight: 0.68,
        fog: Color::new(0.72, 0.84, 0.97, 1.0),
        haze: 0.0034,
        top: Color::new(0.16, 0.42, 0.9, 1.0),
        horizon: Color::new(0.74, 0.86, 0.98, 1.0),
        sea: Color::new(0.07, 0.36, 0.66, 1.0),
    };
}

/// The shadows' picture: its side in pixels, and how much of the world
/// round him it covers (m).
const SHADOW_SIDE: u32 = 2048;
const SHADOW_WIDE: f32 = 90.0;

pub struct Gfx {
    lit: Material,
    depth: Option<(Material, RenderTarget)>,
    soft: Material,
    pub white: Texture2D,
    /// Shadows are wanted (they are dropped where they cost too much).
    pub cast: bool,
}

fn material(fragment: &str, blend: bool, depth_write: bool, uniforms: &[(&str, UniformType)]) -> Option<Material> {
    let mix = BlendState::new(
        Equation::Add,
        BlendFactor::Value(BlendValue::SourceAlpha),
        BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
    );
    let fragment = format!("{PRECISION}{fragment}");
    let uniforms = [&[("ShadowMat", UniformType::Mat4)], uniforms].concat();
    load_material(
        ShaderSource::Glsl { vertex: VERTEX, fragment: &fragment },
        MaterialParams {
            pipeline_params: PipelineParams {
                depth_test: Comparison::LessOrEqual,
                depth_write,
                cull_face: CullFace::Nothing,
                color_blend: blend.then_some(mix),
                ..Default::default()
            },
            uniforms: uniforms.iter().map(|(name, kind)| UniformDesc::new(name, *kind)).collect(),
            textures: if fragment.contains("ShadowMap") { vec!["ShadowMap".to_string()] } else { vec![] },
        },
    )
    .map_err(|e| eprintln!("3D shader: {e}"))
    .ok()
}

impl Gfx {
    pub fn new() -> Option<Gfx> {
        use UniformType::{Float3, Float4};
        let of_lit = [
            ("Sun", Float3),
            ("Eye", Float3),
            ("Fog", Float4),
            ("Light", Float4),
            ("Ground", Float4),
            ("Extra", Float4),
        ];
        let lit = material(FRAGMENT, true, true, &of_lit)?;
        let soft = material(SOFT_FRAGMENT, true, false, &[("Eye", Float3), ("Fog", Float4)])?;
        let white = Texture2D::from_rgba8(1, 1, &[255, 255, 255, 255]);
        // Not on the web: the page would draw everything twice.
        let depth = (!cfg!(target_arch = "wasm32"))
            .then(|| {
                let m = material(DEPTH_FRAGMENT, false, true, &[])?;
                let params = RenderTargetParams { sample_count: 1, depth: true };
                let target = render_target_ex(SHADOW_SIDE, SHADOW_SIDE, params);
                // Its bytes are parts of a number: they cannot be blended.
                target.texture.set_filter(FilterMode::Nearest);
                Some((m, target))
            })
            .flatten();
        lit.set_texture("ShadowMap", depth.as_ref().map_or_else(|| white.clone(), |d| d.1.texture.clone()));
        Some(Gfx { lit, depth, soft, white, cast: true })
    }

    /// Draw what casts shadows round `at` from here on, seen from the sun
    /// (none without them): then [`Gfx::begin`]. Gives that view, to leave
    /// out what it does not see.
    pub fn begin_shadows(&self, sky: &Sky, at: Vec3) -> Option<Mat4> {
        let (m, target) = self.depth.as_ref().filter(|_| self.cast)?;
        let sun = sky.sun.normalize();
        // It moves by whole pixels of the picture, or its edges would crawl.
        let right = sun.cross(Vec3::Y).normalize();
        let up = right.cross(sun);
        let px = SHADOW_WIDE / SHADOW_SIDE as f32;
        let snap = |v: f32| (v / px).round() * px;
        let at = right * snap(at.dot(right)) + up * snap(at.dot(up)) + sun * at.dot(sun);
        let cam = Camera3D {
            position: at + sun * 110.0,
            target: at,
            up,
            fovy: SHADOW_WIDE,
            aspect: Some(1.0),
            projection: Projection::Orthographics,
            render_target: Some(target.clone()),
            z_near: 1.0,
            z_far: 220.0,
            ..Default::default()
        };
        set_camera(&cam);
        clear_background(WHITE);
        let view = cam.matrix();
        m.set_uniform("ShadowMat", view);
        self.lit.set_uniform("ShadowMat", view);
        gl_use_material(m);
        Some(view)
    }

    /// Draw lit from here on, seen from `eye`, `time` seconds in.
    pub fn begin(&self, sky: &Sky, eye: Vec3, time: f32) {
        let fog = vec4(sky.fog.r, sky.fog.g, sky.fog.b, sky.haze);
        self.lit.set_uniform("Sun", sky.sun.normalize());
        self.lit.set_uniform("Eye", eye);
        self.lit.set_uniform("Fog", fog);
        self.lit.set_uniform("Light", vec4(sky.ambient.r, sky.ambient.g, sky.ambient.b, sky.sunlight));
        self.lit.set_uniform("Ground", vec4(sky.bounce.r, sky.bounce.g, sky.bounce.b, 0.0));
        let shadows = self.shadows() as i32 as f32;
        self.lit.set_uniform("Extra", vec4(time, shadows, 1.0 / SHADOW_SIDE as f32, 0.0));
        self.soft.set_uniform("Eye", eye);
        self.soft.set_uniform("Fog", fog);
        gl_use_material(&self.lit);
    }

    /// Whether the sun casts shadows here.
    pub fn shadows(&self) -> bool {
        self.cast && self.depth.is_some()
    }

    /// Draw see-through things from here on (after the solid ones).
    pub fn begin_soft(&self) {
        gl_use_material(&self.soft);
    }

    pub fn end(&self) {
        gl_use_default_material();
    }
}

/// Draw `meshes` placed by `model`.
pub fn draw_at(meshes: &[Mesh], model: Mat4) {
    let gl = unsafe { get_internal_gl() }.quad_gl;
    gl.push_model_matrix(model);
    for m in meshes {
        draw_mesh(m);
    }
    let gl = unsafe { get_internal_gl() }.quad_gl;
    gl.pop_model_matrix();
}

/// The sky behind everything: a gradient from the horizon up (screen
/// pass, before the world).
/// `sun`: where on the screen the sun is, if it is in front.
pub fn draw_sky(sky: &Sky, horizon_y: f32, sun: Option<Vec2>) {
    let (w, h) = (screen_width(), screen_height());
    clear_background(sky.horizon);
    let y = horizon_y.clamp(-h, 2.0 * h);
    let top = sky.top;
    let hor = sky.horizon;
    let v = |x: f32, y: f32, c: Color| Vertex::new(x, y, 0.0, 0.0, 0.0, c);
    let vertices = vec![v(0.0, 0.0, top), v(w, 0.0, top), v(w, y, hor), v(0.0, y, hor)];
    draw_mesh(&Mesh { vertices, indices: vec![0, 1, 2, 0, 2, 3], texture: None });
    if let Some(c) = sun {
        // Its glow, fading out, then the disc.
        let glow = |r: f32, a: f32| {
            let light = |a: f32| Color::new(1.0, 0.97, 0.85, a);
            let n = 32u16;
            let mut vertices = vec![v(c.x, c.y, light(a))];
            for k in 0..=n {
                let t = k as f32 / n as f32 * std::f32::consts::TAU;
                vertices.push(v(c.x + t.cos() * r, c.y + t.sin() * r, light(0.0)));
            }
            let indices = (0..n).flat_map(|k| [0, k + 1, k + 2]).collect();
            draw_mesh(&Mesh { vertices, indices, texture: None });
        };
        glow(h * 0.55, 0.35);
        glow(h * 0.16, 0.7);
        draw_circle(c.x, c.y, h * 0.034, Color::new(1.0, 0.99, 0.93, 1.0));
    }
}

/// Triangles being built: positions, normals, texture coordinates and
/// colours; made into meshes small enough for a draw call each.
#[derive(Clone, Default, Debug)]
pub struct Shape {
    pub pos: Vec<Vec3>,
    pub normal: Vec<Vec3>,
    pub uv: Vec<Vec2>,
    pub colour: Vec<[u8; 4]>,
    /// How shiny each vertex is (as many as there are, or none: matt).
    pub shine: Vec<f32>,
    pub tris: Vec<[u32; 3]>,
}

pub fn rgba(c: Color) -> [u8; 4] {
    [(c.r * 255.0) as u8, (c.g * 255.0) as u8, (c.b * 255.0) as u8, (c.a * 255.0) as u8]
}

impl Shape {
    pub fn vertex(&mut self, p: Vec3, n: Vec3, uv: Vec2, c: Color) -> u32 {
        self.pos.push(p);
        self.normal.push(n);
        self.uv.push(uv);
        self.colour.push(rgba(c));
        (self.pos.len() - 1) as u32
    }

    /// All of it this shiny (0 matt, 1 metal).
    pub fn shiny(mut self, k: f32) -> Shape {
        self.shine = vec![k; self.pos.len()];
        self
    }

    pub fn tri(&mut self, a: u32, b: u32, c: u32) {
        self.tris.push([a, b, c]);
    }

    /// A flat quad a, b, c, d (in order round it), its normal worked out.
    pub fn quad(&mut self, p: [Vec3; 4], uv: [Vec2; 4], c: Color) {
        let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
        let i: Vec<u32> = (0..4).map(|k| self.vertex(p[k], n, uv[k], c)).collect();
        self.tri(i[0], i[1], i[2]);
        self.tri(i[0], i[2], i[3]);
    }

    /// Another shape added, moved by `m` (its normals turned with it).
    pub fn append(&mut self, other: &Shape, m: Mat4) {
        let base = self.pos.len() as u32;
        if !self.shine.is_empty() || !other.shine.is_empty() {
            self.shine.resize(self.pos.len(), 0.0);
            self.shine.extend((0..other.pos.len()).map(|k| other.shine.get(k).copied().unwrap_or(0.0)));
        }
        for k in 0..other.pos.len() {
            self.pos.push(m.transform_point3(other.pos[k]));
            self.normal.push(m.transform_vector3(other.normal[k]).normalize_or_zero());
            self.uv.push(other.uv[k]);
            self.colour.push(other.colour[k]);
        }
        self.tris.extend(other.tris.iter().map(|t| [t[0] + base, t[1] + base, t[2] + base]));
    }

    /// Meshes of it, each small enough for one draw call.
    pub fn meshes(&self, texture: Option<&Texture2D>) -> Vec<Mesh> {
        let mut out = vec![];
        let mut map = vec![u32::MAX; self.pos.len()];
        let mut verts: Vec<Vertex> = vec![];
        let mut idx: Vec<u16> = vec![];
        let mut used: Vec<usize> = vec![];
        let mut flush = |verts: &mut Vec<Vertex>, idx: &mut Vec<u16>, used: &mut Vec<usize>, map: &mut Vec<u32>| {
            if !idx.is_empty() {
                out.push(Mesh {
                    vertices: std::mem::take(verts),
                    indices: std::mem::take(idx),
                    texture: texture.cloned(),
                });
            }
            for k in used.drain(..) {
                map[k] = u32::MAX;
            }
        };
        for t in &self.tris {
            if verts.len() + 3 > MOST_VERTS || idx.len() + 3 > MOST_INDICES {
                flush(&mut verts, &mut idx, &mut used, &mut map);
            }
            for &k in t {
                let k = k as usize;
                if map[k] == u32::MAX {
                    map[k] = verts.len() as u32;
                    used.push(k);
                    let n = self.normal[k];
                    verts.push(Vertex {
                        position: self.pos[k],
                        uv: self.uv[k],
                        color: self.colour[k],
                        normal: vec4(n.x, n.y, n.z, self.shine.get(k).copied().unwrap_or(0.0)),
                    });
                }
                idx.push(map[k] as u16);
            }
        }
        flush(&mut verts, &mut idx, &mut used, &mut map);
        out
    }
}

/// A box from `min` to `max`, one colour.
pub fn cuboid(min: Vec3, max: Vec3, c: Color) -> Shape {
    let mut s = Shape::default();
    let (a, b) = (min, max);
    let p = |x: f32, y: f32, z: f32| vec3(x, y, z);
    let uv = [vec2(0.0, 0.0), vec2(1.0, 0.0), vec2(1.0, 1.0), vec2(0.0, 1.0)];
    // Each face counter-clockwise seen from outside.
    s.quad([p(a.x, a.y, b.z), p(b.x, a.y, b.z), p(b.x, b.y, b.z), p(a.x, b.y, b.z)], uv, c);
    s.quad([p(b.x, a.y, a.z), p(a.x, a.y, a.z), p(a.x, b.y, a.z), p(b.x, b.y, a.z)], uv, c);
    s.quad([p(a.x, a.y, a.z), p(a.x, a.y, b.z), p(a.x, b.y, b.z), p(a.x, b.y, a.z)], uv, c);
    s.quad([p(b.x, a.y, b.z), p(b.x, a.y, a.z), p(b.x, b.y, a.z), p(b.x, b.y, b.z)], uv, c);
    s.quad([p(a.x, b.y, b.z), p(b.x, b.y, b.z), p(b.x, b.y, a.z), p(a.x, b.y, a.z)], uv, c);
    s.quad([p(a.x, a.y, a.z), p(b.x, a.y, a.z), p(b.x, a.y, b.z), p(a.x, a.y, b.z)], uv, c);
    s
}

/// A sphere (ellipsoid with `scale`) of `rings` × `segs` facets.
pub fn sphere(centre: Vec3, scale: Vec3, rings: u32, segs: u32, c: Color) -> Shape {
    let mut s = Shape::default();
    for i in 0..=rings {
        let v = i as f32 / rings as f32;
        let th = v * std::f32::consts::PI;
        for j in 0..=segs {
            let u = j as f32 / segs as f32;
            let ph = u * std::f32::consts::TAU;
            let n = vec3(th.sin() * ph.cos(), th.cos(), th.sin() * ph.sin());
            s.vertex(centre + n * scale, (n / scale).normalize_or_zero(), vec2(u, v), c);
        }
    }
    let row = segs + 1;
    for i in 0..rings {
        for j in 0..segs {
            let (a, b) = (i * row + j, (i + 1) * row + j);
            s.tri(a, b, b + 1);
            s.tri(a, b + 1, a + 1);
        }
    }
    s
}

/// A cylinder or cone along y from `y0` (radius `r0`) to `y1` (`r1`), capped.
pub fn cylinder(centre: Vec3, y0: f32, y1: f32, r0: f32, r1: f32, segs: u32, c: Color) -> Shape {
    let mut s = Shape::default();
    let slope = (r0 - r1) / (y1 - y0).abs().max(1e-3);
    for j in 0..=segs {
        let a = j as f32 / segs as f32 * std::f32::consts::TAU;
        let (x, z) = (a.cos(), a.sin());
        let n = vec3(x, slope, z).normalize();
        s.vertex(centre + vec3(x * r0, y0, z * r0), n, vec2(j as f32 / segs as f32, 0.0), c);
        s.vertex(centre + vec3(x * r1, y1, z * r1), n, vec2(j as f32 / segs as f32, 1.0), c);
    }
    for j in 0..segs {
        let (a, b) = (j * 2, j * 2 + 2);
        s.tri(a, a + 1, b + 1);
        s.tri(a, b + 1, b);
    }
    for (y, r, up) in [(y0, r0, -1.0f32), (y1, r1, 1.0)] {
        if r <= 0.0 {
            continue;
        }
        let mid = s.vertex(centre + vec3(0.0, y, 0.0), vec3(0.0, up, 0.0), vec2(0.5, 0.5), c);
        let first = s.pos.len() as u32;
        for j in 0..=segs {
            let a = j as f32 / segs as f32 * std::f32::consts::TAU;
            s.vertex(centre + vec3(a.cos() * r, y, a.sin() * r), vec3(0.0, up, 0.0), vec2(0.5, 0.5), c);
        }
        for j in 0..segs {
            s.tri(mid, first + j, first + j + 1);
        }
    }
    s
}

/// A ring (torus) round the y axis: radius `r`, tube `t`.
pub fn torus(r: f32, t: f32, segs: u32, sides: u32, c: Color) -> Shape {
    let mut s = Shape::default();
    for i in 0..=segs {
        let a = i as f32 / segs as f32 * std::f32::consts::TAU;
        let centre = vec3(a.cos() * r, 0.0, a.sin() * r);
        let out = vec3(a.cos(), 0.0, a.sin());
        for j in 0..=sides {
            let b = j as f32 / sides as f32 * std::f32::consts::TAU;
            let n = out * b.cos() + Vec3::Y * b.sin();
            s.vertex(centre + n * t, n, vec2(i as f32 / segs as f32, j as f32 / sides as f32), c);
        }
    }
    let row = sides + 1;
    for i in 0..segs {
        for j in 0..sides {
            let (a, b) = (i * row + j, (i + 1) * row + j);
            s.tri(a, b, b + 1);
            s.tri(a, b + 1, a + 1);
        }
    }
    s
}

/// A procedural texture: a checker of two colours (2 × 2 squares), `px`
/// pixels a side. `blades`: grass (short strokes, lighter and darker);
/// without them, grains of earth. `line`: how dark the squares' edges are.
pub fn checker(a: Color, b: Color, px: u32, blades: bool, line: f32) -> Texture2D {
    let mut rng = 0x2f6e_2b1du32;
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        rng
    };
    // Light and dark: strokes four pixels tall, or specks.
    let mut tone = vec![0i32; (px * px) as usize];
    for _ in 0..px * px / if blades { 9 } else { 12 } {
        let (x, y) = (next() % px, next() % px);
        let k = if next() % 2 == 0 { 1 } else { -1 };
        let (w, h) = if blades { (1, 3 + next() % 4) } else { (1 + next() % 3, 1 + next() % 2) };
        for j in 0..h {
            for i in 0..w {
                tone[((y + j) % px * px + (x + i) % px) as usize] += k;
            }
        }
    }
    let cell = px / 2;
    let mut data = Vec::with_capacity((px * px * 4) as usize);
    for y in 0..px {
        for x in 0..px {
            let c = if (x / cell + y / cell).is_multiple_of(2) { a } else { b };
            let edge = x % cell < px / 128 || y % cell < px / 128;
            let t = tone[(y * px + x) as usize].clamp(-2, 2) as f32;
            let k = (1.0 + t * 0.045) * if edge { 1.0 - line } else { 1.0 };
            data.extend([c.r, c.g, c.b].map(|v| (v * k * 255.0).clamp(0.0, 255.0) as u8));
            data.push(255);
        }
    }
    let t = Texture2D::from_rgba8(px as u16, px as u16, &data);
    repeat(&t);
    t
}

/// Tiled over the ground (and smoothed into the distance).
pub fn repeat(t: &Texture2D) {
    use macroquad::miniquad::{FilterMode as F, MipmapFilterMode, TextureWrap};
    let id = t.raw_miniquad_id();
    let ctx = unsafe { get_internal_gl() }.quad_context;
    ctx.texture_set_wrap(id, TextureWrap::Repeat, TextureWrap::Repeat);
    ctx.texture_generate_mipmaps(id);
    ctx.texture_set_min_filter(id, F::Linear, MipmapFilterMode::Linear);
    ctx.texture_set_mag_filter(id, F::Nearest);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn big_shapes_are_cut_into_meshes_that_fit_a_draw_call() {
        // A grid of 120 × 120 quads: 28 800 triangles.
        let mut s = Shape::default();
        let n = 120;
        for i in 0..=n {
            for j in 0..=n {
                s.vertex(vec3(i as f32, 0.0, j as f32), Vec3::Y, Vec2::ZERO, WHITE);
            }
        }
        for i in 0..n {
            for j in 0..n {
                let a = i * (n + 1) + j;
                s.tri(a, a + n + 1, a + n + 2);
                s.tri(a, a + n + 2, a + 1);
            }
        }
        let meshes = s.meshes(None);
        assert!(meshes.len() > 1);
        let tris: usize = meshes.iter().map(|m| m.indices.len() / 3).sum();
        assert_eq!(tris, s.tris.len(), "every triangle drawn once");
        for m in &meshes {
            assert!(m.vertices.len() <= MOST_VERTS && m.indices.len() <= MOST_INDICES);
            assert!(m.indices.iter().all(|&i| (i as usize) < m.vertices.len()));
        }
        // Positions survive the cut.
        let m = &meshes[0];
        let t = &s.tris[0];
        assert_eq!(m.vertices[m.indices[1] as usize].position, s.pos[t[1] as usize]);
    }

    #[test]
    fn shapes_face_outwards() {
        let b = cuboid(Vec3::splat(-1.0), Vec3::splat(1.0), WHITE);
        for t in &b.tris {
            let (p, n) = (b.pos[t[0] as usize], b.normal[t[0] as usize]);
            let face = (b.pos[t[1] as usize] - p).cross(b.pos[t[2] as usize] - p);
            assert!(face.dot(n) > 0.0, "winding agrees with the normal");
            assert!(n.dot(p) > 0.0, "the normal points out");
        }
        let s = sphere(Vec3::ZERO, Vec3::ONE, 6, 8, WHITE);
        assert!(s.pos.iter().zip(&s.normal).all(|(p, n)| (p.normalize() - *n).length() < 1e-3));
        let r = torus(2.0, 0.5, 12, 6, WHITE);
        assert!(r.pos.iter().all(|p| ((p.x * p.x + p.z * p.z).sqrt() - 2.0).abs() <= 0.5 + 1e-3));
    }
}
