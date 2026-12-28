//! OpenGL 3.3 core through glow. One shader: flat-shaded polygons with a colour
//! per vertex, one light, the palette's sky and fog, and a 2D mode for the HUD.
//! The ordered 4x4 dither is the look (`look.rs`): the ground, the sky and the fog
//! land on the place's ramp of colours, a mech's light comes in steps, the fog
//! tints things in steps, and the few things that fade do it by
//! skipping pixels. Never blending. Cell 0 turns the dither off (smooth shading).
use glow::HasContext;
use stompy_sim::math::*;

pub const FLOATS: usize = 9; // pos, normal, colour per vertex
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Lit = 0,
    Emissive = 1,
    Sky = 2,
    Hud = 3,
    /// Lit, but in one metal: each colour's brightness times the colour given (a statue).
    Metal = 4,
}
pub struct Mesh {
    vao: glow::VertexArray,
    vbo: glow::Buffer,
    pub n: i32,
}
struct Uniforms {
    vp: glow::UniformLocation,
    eye: glow::UniformLocation,
    light: glow::UniformLocation,
    shade: glow::UniformLocation,
    mode: glow::UniformLocation,
    fog: glow::UniformLocation,
    fog_range: glow::UniformLocation,
    dither: glow::UniformLocation,
    pat: glow::UniformLocation,
    pat_n: glow::UniformLocation,
    frame: glow::UniformLocation,
    zen: glow::UniformLocation,
    hor: glow::UniformLocation,
    cell: glow::UniformLocation,
    world: glow::UniformLocation,
    ramp: glow::UniformLocation,
    tone: glow::UniformLocation,
    cut: glow::UniformLocation,
    cut_k: glow::UniformLocation,
    inside: glow::UniformLocation,
    top: glow::UniformLocation,
    glow: glow::UniformLocation,
    fill: glow::UniformLocation,
}
pub struct Gl {
    pub gl: glow::Context,
    u: Uniforms,
    inst: glow::Buffer,
    pub draws: usize,
    /// Triangles drawn this frame (instances counted).
    pub tris: usize,
}
const VS: &str = r#"#version 330 core
layout(location=0) in vec3 aPos; layout(location=1) in vec3 aNrm; layout(location=2) in vec3 aCol;
layout(location=3) in vec4 m0; layout(location=4) in vec4 m1; layout(location=5) in vec4 m2; layout(location=6) in vec4 m3; layout(location=7) in vec4 aInst;
uniform mat4 uVP; uniform vec3 uEye; uniform vec3 uLight; uniform vec3 uShade; uniform int uMode;
out vec3 vCol; out float vDist; out float vDiff; out float vEm; out float vCov; out vec3 vWp;
void main() {
  mat4 M = mat4(m0, m1, m2, m3);
  vec4 wp = M * vec4(aPos, 1.0);
  vWp = wp.xyz;
  vec3 n = normalize(mat3(M) * aNrm);
  vec3 col = uMode == 4 ? vec3(0.35 + 0.9 * dot(aCol, vec3(0.299, 0.587, 0.114))) * aInst.rgb
                        : aCol * aInst.rgb;
  // The instance's last number packs its glow (0..1) and, above 2, sixteenths still drawn.
  float k = floor(aInst.a / 2.0);
  vCov = k < 1.0 ? 1.0 : k / 16.0;
  float em = max(aInst.a - 2.0 * k, uMode == 1 ? 1.0 : 0.0);
  float diff = max(0.0, dot(n, uLight)) * 0.72 + 0.28 + 0.1 * n.y;
  vCol = uMode == 2 ? normalize(aPos) : col;
  vDiff = diff; vEm = (uMode == 0 || uMode == 4) ? em : 1.0;
  vDist = length(wp.xyz - uEye);
  if (uMode == 2) { gl_Position = uVP * vec4(uEye + normalize(aPos) * 1500.0, 1.0); gl_Position.z = gl_Position.w * 0.9999; }
  else gl_Position = uVP * wp;
}"#;
const FS: &str = r#"#version 330 core
in vec3 vCol; in float vDist; in float vDiff; in float vEm; in float vCov; in vec3 vWp; out vec4 o;
// The line of sight cut: ground between the eye and uCut.xyz (within uCut.w of the line, a cone
// narrower near the eye, stopping short of the end) is cut away to the hatch, as much as uCutK.
uniform vec3 uEye; uniform vec4 uCut; uniform float uCutK;
// The camera's inside the ground: what's past everything (the sky) is the ground too, hatched.
// (Only that: the tunnels it sees into from there are drawn clean.)
uniform int uInside;
// Printing (docs/specs/13-furnace-and-surgeon.md): above uTop.x nothing yet; the uTop.y just
// under it is molten, cooling to its paint through the dither. Off when uTop.z is 0.
uniform vec3 uTop;
// Pointed out (docs/specs/25-the-glow.md): the glow's colour, and how strong it is (0 off). uFill:
// it stands as high as uFill.x, a bright line along its top, when uFill.y is 1.
uniform vec4 uGlow; uniform vec2 uFill;
uniform vec3 uFog; uniform vec2 uFogRange; uniform int uMode; uniform float uDither; uniform vec3 uZen; uniform vec3 uHor;
uniform vec3 uShade; uniform int uCell; uniform int uWorld; uniform vec3 uRamp[9]; uniform vec3 uTone;
// The pattern (`dither.rs`): a square of uPatN by uPatN thresholds, a byte each, tiled over the
// screen. uPatN 0: white noise, a hash of the pixel and the frame.
uniform uvec4 uPat[64]; uniform int uPatN; uniform int uFrame;
float bayer(ivec2 p) {
  if (uPatN == 0) {
    uint h = uint(p.x) * 1973u + uint(p.y) * 9277u + uint(uFrame) * 26699u;
    h = (h ^ (h >> 13)) * 1274126177u; h ^= h >> 16;
    return (float(h & 1023u) + 0.5) / 1024.0;
  }
  int m = uPatN - 1, i = (p.y & m) * uPatN + (p.x & m);
  uint w = uPat[i >> 4][(i >> 2) & 3];
  return (float((w >> (uint(i & 3) * 8u)) & 255u) + 0.5) / 256.0;
}
float lum(vec3 c) { return dot(c, vec3(0.299, 0.587, 0.114)); }
// A brightness onto the ramp: the two colours it falls between, picked by the dither.
vec3 ramp(float l, float th) {
  float t = pow(clamp((l - uTone.x) / (uTone.y - uTone.x), 0.0, 1.0), uTone.z) * 8.0;
  float i = floor(t);
  if (t - i > th) i += 1.0;
  return uRamp[int(min(i, 8.0))];
}
void main() {
  ivec2 p = ivec2(gl_FragCoord.xy) / max(uCell, 1);
  float th = bayer(p), th2 = bayer(p.yx + ivec2(2, 1));
  if (th >= min(uDither, vCov)) discard;
  if (uTop.z > 0.5 && vWp.y > uTop.x) discard;
  // Looking through the ground: a diagonal hatch, a line two cells thick every eighth (a cut
  // section's own pattern on a drawing), not the dither the rest of the world is drawn with.
  bool hatch = ((p.x + p.y) & 7) < 2;
  if (uCutK > 0.0) {
    vec3 dl = uCut.xyz - uEye;
    float len2 = dot(dl, dl);
    float t = dot(vWp - uEye, dl) / max(len2, 1e-4);
    float stop = 1.0 - 3.5 / max(sqrt(len2), 3.6);
    if (t > 0.0 && t < stop) {
      float r = uCut.w * mix(0.5, 1.0, t / stop);
      float dd = length(vWp - (uEye + dl * t));
      float cut = (1.0 - smoothstep(r * 0.5, r, dd)) * uCutK;
      // (the ground leaves its hatch; what's built goes altogether, so you see your demigod clean)
      if ((uWorld == 0 || !hatch) && th2 < cut) discard;
    }
  }
  if (uMode == 3) { o = vec4(vCol, 1.0); return; }
  float f = clamp((vDist - uFogRange.x) / (uFogRange.y - uFogRange.x), 0.0, 1.0);
  f = f * f * (3.0 - 2.0 * f);
  vec3 c;
  if (uMode == 2 && uInside == 1) {
    c = hatch ? uRamp[2] : uRamp[0];
  } else if (uMode == 2) {
    c = mix(uHor, uZen, smoothstep(-0.02, 0.35, vCol.y));
    if (uCell > 0) c = ramp(lum(c), th);
  } else if (uCell == 0) {
    c = mix(mix(vCol * vDiff * uShade, vCol, vEm), uFog, f);
  } else if (uWorld == 1) {
    // The ground: lit and fogged, then onto the ramp, so shadow and distance walk its colours.
    c = ramp(lum(mix(vCol * vDiff * uShade, uFog, f)), th);
  } else {
    // A mech, a shot, a spark: its own colour, the light in fifths, the fog tinting it.
    float d = vEm < 1.0 ? max(floor(vDiff * 5.0 + th) / 5.0, 0.2) : vDiff;
    c = mix(vCol * d * uShade, vCol, vEm);
    // (it tints them, in eighths with the dither between: dots of the bare sky on a dark building
    // read as fairy lights)
    c = mix(c, ramp(lum(uFog), th), floor(f * 8.0 + th2) / 8.0);
  }
  if (uGlow.a > 0.0 && uWorld == 0 && uMode != 2 && vEm < 0.5) {
    // Its edges most, its faces a little, over the fog, by the dither like everything else.
    // (the face's way out worked out here, so only what glows pays for it)
    vec3 n = normalize(cross(dFdx(vWp), dFdy(vWp)));
    float rim = 1.0 - abs(dot(n, normalize(uEye - vWp)));
    float a = uGlow.a * (0.16 + 0.8 * rim * rim);
    if (uFill.y > 0.5) {
      float under = uFill.x - vWp.y;
      a = under < 0.0 ? a * 0.4 : (under < 0.5 ? 1.0 : 0.55);
    }
    if (uCell == 0) c = mix(c, uGlow.rgb, a);
    else if (th2 < a) c = uGlow.rgb;
  }
  if (uTop.z > 0.5) {
    float k = (uTop.x - vWp.y) / max(uTop.y, 1e-3);
    if (k < th2 * 0.5) c = vec3(1.0, 0.86, 0.42);
    else if (k < th2) c = vec3(1.0, 0.42, 0.08);
  }
  o = vec4(c, 1.0);
}"#;
fn bytes(v: &[f32]) -> &[u8] {
    // SAFETY: f32 has no padding and any byte pattern of it is a valid u8 sequence.
    unsafe { std::slice::from_raw_parts(v.as_ptr() as *const u8, std::mem::size_of_val(v)) }
}
impl Gl {
    pub fn new(gl: glow::Context) -> Result<Gl, String> {
        unsafe {
            println!(
                "GL: {} on {}",
                gl.get_parameter_string(glow::VERSION),
                gl.get_parameter_string(glow::RENDERER)
            );
            let prog = gl.create_program()?;
            for (kind, src) in [(glow::VERTEX_SHADER, VS), (glow::FRAGMENT_SHADER, FS)] {
                let s = gl.create_shader(kind)?;
                gl.shader_source(s, src);
                gl.compile_shader(s);
                if !gl.get_shader_compile_status(s) {
                    return Err(format!("shader: {}", gl.get_shader_info_log(s)));
                }
                gl.attach_shader(prog, s);
            }
            gl.link_program(prog);
            if !gl.get_program_link_status(prog) {
                return Err(format!("link: {}", gl.get_program_info_log(prog)));
            }
            gl.use_program(Some(prog));
            let loc = |n: &str| {
                gl.get_uniform_location(prog, n)
                    .ok_or(format!("no uniform {n}"))
            };
            let u = Uniforms {
                vp: loc("uVP")?,
                eye: loc("uEye")?,
                light: loc("uLight")?,
                shade: loc("uShade")?,
                mode: loc("uMode")?,
                fog: loc("uFog")?,
                fog_range: loc("uFogRange")?,
                dither: loc("uDither")?,
                pat: loc("uPat")?,
                pat_n: loc("uPatN")?,
                frame: loc("uFrame")?,
                zen: loc("uZen")?,
                hor: loc("uHor")?,
                cell: loc("uCell")?,
                world: loc("uWorld")?,
                ramp: loc("uRamp")?,
                tone: loc("uTone")?,
                cut: loc("uCut")?,
                cut_k: loc("uCutK")?,
                inside: loc("uInside")?,
                top: loc("uTop")?,
                glow: loc("uGlow")?,
                fill: loc("uFill")?,
            };
            gl.uniform_1_i32(Some(&u.inside), 0);
            gl.uniform_1_f32(Some(&u.cut_k), 0.);
            gl.uniform_3_f32(Some(&u.top), 0., 0., 0.);
            gl.enable(glow::DEPTH_TEST);
            gl.enable(glow::CULL_FACE);
            gl.cull_face(glow::BACK);
            gl.disable(glow::BLEND);
            let inst = gl.create_buffer()?;
            Ok(Gl {
                gl,
                u,
                inst,
                draws: 0,
                tris: 0,
            })
        }
    }
    pub fn begin(&mut self, w: i32, h: i32, clear: [f32; 3]) {
        unsafe {
            self.gl.viewport(0, 0, w, h);
            self.gl.clear_color(clear[0], clear[1], clear[2], 1.);
            self.gl.depth_mask(true);
            self.gl
                .clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
        }
        self.draws = 0;
        self.tris = 0;
        self.dither(1.);
    }
    pub fn camera(&self, vp: &M4, eye: V3) {
        unsafe {
            self.gl
                .uniform_matrix_4_f32_slice(Some(&self.u.vp), false, &vp.0);
            self.gl
                .uniform_3_f32(Some(&self.u.eye), eye.x, eye.y, eye.z);
        }
    }
    pub fn light(&self, l: [f32; 3], shade: [f32; 3], fog: [f32; 3], near: f32, far: f32) {
        unsafe {
            self.gl.uniform_3_f32(Some(&self.u.light), l[0], l[1], l[2]);
            self.gl
                .uniform_3_f32(Some(&self.u.shade), shade[0], shade[1], shade[2]);
            self.gl
                .uniform_3_f32(Some(&self.u.fog), fog[0], fog[1], fog[2]);
            self.gl.uniform_2_f32(Some(&self.u.fog_range), near, far);
        }
    }
    pub fn sky(&self, zen: [f32; 3], hor: [f32; 3]) {
        unsafe {
            self.gl
                .uniform_3_f32(Some(&self.u.zen), zen[0], zen[1], zen[2]);
            self.gl
                .uniform_3_f32(Some(&self.u.hor), hor[0], hor[1], hor[2]);
        }
    }
    pub fn mode(&self, m: Mode) {
        unsafe {
            self.gl.uniform_1_i32(Some(&self.u.mode), m as i32);
            if m == Mode::Hud {
                self.gl.disable(glow::DEPTH_TEST);
                self.gl.disable(glow::CULL_FACE);
            } else {
                self.gl.enable(glow::DEPTH_TEST);
                if m == Mode::Sky {
                    self.gl.disable(glow::CULL_FACE)
                } else {
                    self.gl.enable(glow::CULL_FACE)
                }
            }
        }
    }
    /// What's drawn next shows from behind too (until the next `mode`).
    pub fn both_sides(&self) {
        unsafe { self.gl.disable(glow::CULL_FACE) }
    }
    /// The look for this frame: the dither's cell in pixels (0: off), the place's ramp and its
    /// tone range (darkest, lightest, gamma).
    pub fn look(&self, cell: u32, ramp: &[[f32; 3]; crate::look::RAMP], tone: [f32; 3]) {
        let flat: Vec<f32> = ramp.iter().flatten().copied().collect();
        unsafe {
            self.gl.uniform_1_i32(Some(&self.u.cell), cell as i32);
            self.gl.uniform_3_f32_slice(Some(&self.u.ramp), &flat);
            self.gl
                .uniform_3_f32(Some(&self.u.tone), tone[0], tone[1], tone[2]);
        }
    }
    /// The dither's pattern (`dither.rs`; 0 is the look) and the frame, for white noise's.
    pub fn pattern(&self, k: usize, frame: u32) {
        let (n, w) = crate::dither::table(k);
        unsafe {
            self.gl.uniform_1_i32(Some(&self.u.pat_n), n);
            self.gl.uniform_1_i32(Some(&self.u.frame), frame as i32);
            if n > 0 {
                self.gl.uniform_4_u32_slice(Some(&self.u.pat), w);
            }
        }
    }
    /// Printing: what's drawn next stops at height `y`, the `band` m under it molten (`None`:
    /// whole again).
    pub fn print_top(&self, top: Option<(f32, f32)>) {
        let (y, band, on) = top.map_or((0., 0., 0.), |(y, b)| (y, b, 1.));
        unsafe { self.gl.uniform_3_f32(Some(&self.u.top), y, band, on) }
    }
    /// What's drawn next is pointed out (`stompy_sim::mark`): it glows `col`, this strong (0: no
    /// glow), and up to height `fill` if there is one.
    pub fn glow(&self, col: [f32; 3], k: f32, fill: Option<f32>) {
        let (y, on) = fill.map_or((0., 0.), |y| (y, 1.));
        unsafe {
            self.gl
                .uniform_4_f32(Some(&self.u.glow), col[0], col[1], col[2], k);
            self.gl.uniform_2_f32(Some(&self.u.fill), y, on);
        }
    }
    /// The line of sight to `at` through the ground: ground near the line from the eye to it,
    /// within `r` m (narrower near the eye), dithered away, as much as `k` (0 none, 1 most of
    /// it). Only what's drawn while it's on, and only short of `at` itself: the ground, for the
    /// digger; what's built, at home.
    pub fn cut(&self, at: V3, r: f32, k: f32) {
        unsafe {
            self.gl
                .uniform_4_f32(Some(&self.u.cut), at.x, at.y, at.z, r);
            self.gl.uniform_1_f32(Some(&self.u.cut_k), k);
        }
    }
    /// The camera's inside the ground: the sky's drawn as the ground, hatched.
    pub fn inside(&self, on: bool) {
        unsafe { self.gl.uniform_1_i32(Some(&self.u.inside), on as i32) }
    }
    /// The ground (onto the ramp) or everything else (its own colours).
    pub fn world(&self, on: bool) {
        unsafe { self.gl.uniform_1_i32(Some(&self.u.world), on as i32) }
    }
    /// 1: solid. Less: an ordered 4x4 dither of drawn and skipped pixels, the 1996 see-through.
    pub fn dither(&self, coverage: f32) {
        unsafe { self.gl.uniform_1_f32(Some(&self.u.dither), coverage) }
    }
    pub fn depth(&self, test: bool, write: bool) {
        unsafe {
            if test {
                self.gl.enable(glow::DEPTH_TEST)
            } else {
                self.gl.disable(glow::DEPTH_TEST)
            }
            self.gl.depth_mask(write);
        }
    }
    pub fn upload(&self, v: &[f32]) -> Mesh {
        unsafe {
            let gl = &self.gl;
            let vao = gl.create_vertex_array().expect("vao");
            let vbo = gl.create_buffer().expect("vbo");
            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(v), glow::STATIC_DRAW);
            let st = (FLOATS * 4) as i32;
            for (i, off) in [(0, 0), (1, 12), (2, 24)] {
                gl.enable_vertex_attrib_array(i);
                gl.vertex_attrib_pointer_f32(i, 3, glow::FLOAT, false, st, off);
            }
            gl.bind_vertex_array(None);
            Mesh {
                vao,
                vbo,
                n: (v.len() / FLOATS) as i32,
            }
        }
    }
    /// Re-upload a mesh that changes every frame (the HUD).
    pub fn update(&self, m: &mut Option<Mesh>, v: &[f32]) {
        match m {
            None => *m = Some(self.upload(v)),
            Some(m) => unsafe {
                self.gl.bind_buffer(glow::ARRAY_BUFFER, Some(m.vbo));
                self.gl
                    .buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(v), glow::STREAM_DRAW);
                m.n = (v.len() / FLOATS) as i32;
            },
        }
    }
    pub fn free(&self, m: Mesh) {
        unsafe {
            self.gl.delete_vertex_array(m.vao);
            self.gl.delete_buffer(m.vbo);
        }
    }
    /// One draw: the model matrix and a colour multiplier ride in generic attributes.
    pub fn draw(&mut self, m: &Mesh, model: &M4, col: [f32; 3], emissive: f32) {
        if m.n == 0 {
            return;
        }
        unsafe {
            let gl = &self.gl;
            gl.bind_vertex_array(Some(m.vao));
            for i in 3..=7 {
                gl.disable_vertex_attrib_array(i);
            }
            for c in 0..4 {
                let k = c * 4;
                gl.vertex_attrib_4_f32(
                    3 + c as u32,
                    model.0[k],
                    model.0[k + 1],
                    model.0[k + 2],
                    model.0[k + 3],
                );
            }
            gl.vertex_attrib_4_f32(7, col[0], col[1], col[2], emissive);
            gl.draw_arrays(glow::TRIANGLES, 0, m.n);
        }
        self.draws += 1;
        self.tris += m.n as usize / 3;
    }
    pub fn draw_plain(&mut self, m: &Mesh, model: &M4) {
        self.draw(m, model, [1., 1., 1.], 0.);
    }
    /// Only its first `n` vertices (a page printing).
    pub fn draw_first(&mut self, m: &Mesh, n: i32, model: &M4) {
        let part = Mesh {
            n: n.clamp(0, m.n),
            ..*m
        };
        self.draw_plain(&part, model);
    }
    /// Many copies of one shape: each instance is a matrix and a colour with its glow (20 floats).
    pub fn draw_inst(&mut self, m: &Mesh, inst: &[f32]) {
        let count = (inst.len() / 20) as i32;
        if m.n == 0 || count == 0 {
            return;
        }
        unsafe {
            let gl = &self.gl;
            gl.bind_vertex_array(Some(m.vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.inst));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(inst), glow::STREAM_DRAW);
            for i in 0..5u32 {
                gl.enable_vertex_attrib_array(3 + i);
                gl.vertex_attrib_pointer_f32(3 + i, 4, glow::FLOAT, false, 80, (i * 16) as i32);
                gl.vertex_attrib_divisor(3 + i, 1);
            }
            gl.draw_arrays_instanced(glow::TRIANGLES, 0, m.n, count);
            for i in 0..5u32 {
                gl.vertex_attrib_divisor(3 + i, 0);
                gl.disable_vertex_attrib_array(3 + i);
            }
            gl.bind_vertex_array(None);
        }
        self.draws += 1;
        self.tris += m.n as usize / 3 * count as usize;
    }
    /// How far off each pixel is (m, along the view), top row first, for a view from `near` to
    /// `far`.
    pub fn read_far(&self, w: i32, h: i32, near: f32, far: f32) -> Vec<f32> {
        let mut px = vec![0f32; (w * h) as usize];
        unsafe {
            // SAFETY: a float's bytes, written by GL; any pattern of them is a float.
            let raw = std::slice::from_raw_parts_mut(px.as_mut_ptr() as *mut u8, px.len() * 4);
            self.gl.pixel_store_i32(glow::PACK_ALIGNMENT, 1);
            self.gl.read_pixels(
                0,
                0,
                w,
                h,
                glow::DEPTH_COMPONENT,
                glow::FLOAT,
                glow::PixelPackData::Slice(raw),
            );
        }
        let away = |d: f32| 2. * near * far / (far + near - (2. * d - 1.) * (far - near));
        let rows = px.chunks(w as usize).rev();
        rows.flat_map(|r| r.iter().map(|&d| away(d))).collect()
    }
    /// The frame as RGB, top row first.
    pub fn read_pixels(&self, w: i32, h: i32) -> Vec<u8> {
        let mut px = vec![0u8; (w * h * 3) as usize];
        unsafe {
            self.gl.pixel_store_i32(glow::PACK_ALIGNMENT, 1);
            self.gl.read_pixels(
                0,
                0,
                w,
                h,
                glow::RGB,
                glow::UNSIGNED_BYTE,
                glow::PixelPackData::Slice(&mut px),
            );
        }
        let row = (w * 3) as usize;
        let mut out = Vec::with_capacity(px.len());
        for y in (0..h as usize).rev() {
            out.extend_from_slice(&px[y * row..(y + 1) * row]);
        }
        out
    }
}
