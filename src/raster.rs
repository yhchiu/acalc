//! CPU painter for egui meshes.
//!
//! The default renderer on Windows and Linux follows `egui_glow`:
//! colors are premultiplied sRGB, vertex color and texture are multiplied in
//! gamma space, and blending is `src + dst * (1 - src.a)`.
//!
//! Triangles are filled with integer edge functions in 1/256 pixel steps and
//! the top-left rule, so two triangles that share an edge never paint the same
//! pixel twice. That matters because egui draws anti-aliased edges as thin
//! translucent triangles next to opaque ones.

use std::collections::HashMap;
use std::ops::Range;

use eframe::egui::epaint::textures::{TextureFilter, TexturesDelta};
use eframe::egui::epaint::{
    ClippedPrimitive, ImageData, ImageDelta, Mesh, Primitive, TextureId, Vertex,
};
use eframe::egui::{Color32, Rect};

/// Sub-pixel steps per pixel for vertex positions.
const SUB: i64 = 256;

/// RGBA texture with premultiplied alpha.
struct Texture {
    width: usize,
    height: usize,
    pixels: Vec<[u8; 4]>,
    linear: bool,
}

impl Texture {
    fn sample(&self, u: f32, v: f32) -> [f32; 4] {
        if self.linear {
            self.sample_linear(u, v)
        } else {
            self.sample_nearest(u, v)
        }
    }

    fn texel(&self, x: usize, y: usize) -> [f32; 4] {
        let p = self.pixels[y * self.width + x];
        [p[0] as f32, p[1] as f32, p[2] as f32, p[3] as f32]
    }

    fn sample_nearest(&self, u: f32, v: f32) -> [f32; 4] {
        let x = ((u * self.width as f32) as isize).clamp(0, self.width as isize - 1);
        let y = ((v * self.height as f32) as isize).clamp(0, self.height as isize - 1);
        self.texel(x as usize, y as usize)
    }

    fn sample_linear(&self, u: f32, v: f32) -> [f32; 4] {
        let fx = u * self.width as f32 - 0.5;
        let fy = v * self.height as f32 - 0.5;
        let x0 = fx.floor();
        let y0 = fy.floor();
        let tx = fx - x0;
        let ty = fy - y0;
        let max_x = self.width as isize - 1;
        let max_y = self.height as isize - 1;
        let xa = (x0 as isize).clamp(0, max_x) as usize;
        let xb = (x0 as isize + 1).clamp(0, max_x) as usize;
        let ya = (y0 as isize).clamp(0, max_y) as usize;
        let yb = (y0 as isize + 1).clamp(0, max_y) as usize;
        let p00 = self.texel(xa, ya);
        let p10 = self.texel(xb, ya);
        let p01 = self.texel(xa, yb);
        let p11 = self.texel(xb, yb);
        let mut out = [0.0; 4];
        for i in 0..4 {
            let top = p00[i] + (p10[i] - p00[i]) * tx;
            let bottom = p01[i] + (p11[i] - p01[i]) * tx;
            out[i] = top + (bottom - top) * ty;
        }
        out
    }
}

/// Target pixels as `0x00RRGGBB`, one `u32` per pixel, rows top to bottom.
pub struct Target<'a> {
    pub pixels: &'a mut [u32],
    pub width: usize,
    pub height: usize,
}

/// Paints egui output into a pixel buffer.
#[derive(Default)]
pub struct Painter {
    textures: HashMap<TextureId, Texture>,
}

impl Painter {
    pub fn new() -> Self {
        Self::default()
    }

    /// Clears `target` to `clear` and paints every mesh in `primitives`.
    pub fn paint(
        &mut self,
        target: &mut Target<'_>,
        pixels_per_point: f32,
        clear: Color32,
        primitives: &[ClippedPrimitive],
        textures_delta: &TexturesDelta,
    ) {
        for (id, delta) in &textures_delta.set {
            self.set_texture(*id, delta);
        }
        let background = pack([clear.r(), clear.g(), clear.b()]);
        target.pixels.fill(background);
        for clipped in primitives {
            if let Primitive::Mesh(mesh) = &clipped.primitive {
                let clip = clip_box(clipped.clip_rect, pixels_per_point, target);
                if clip[0] < clip[2] && clip[1] < clip[3] {
                    self.paint_mesh(target, pixels_per_point, clip, mesh);
                }
            }
        }
        for id in &textures_delta.free {
            self.textures.remove(id);
        }
    }

    fn set_texture(&mut self, id: TextureId, delta: &ImageDelta) {
        let (width, height, pixels): (usize, usize, Vec<[u8; 4]>) = match &delta.image {
            ImageData::Color(image) => (
                image.width(),
                image.height(),
                image.pixels.iter().map(|c| c.to_array()).collect(),
            ),
            ImageData::Font(image) => (
                image.width(),
                image.height(),
                image.srgba_pixels(None).map(|c| c.to_array()).collect(),
            ),
        };
        let linear = delta.options.magnification == TextureFilter::Linear;
        match delta.pos {
            None => {
                self.textures.insert(
                    id,
                    Texture {
                        width,
                        height,
                        pixels,
                        linear,
                    },
                );
            }
            Some([x, y]) => {
                let Some(texture) = self.textures.get_mut(&id) else {
                    return;
                };
                for row in 0..height {
                    let ty = y + row;
                    if ty >= texture.height {
                        break;
                    }
                    let n = width.min(texture.width.saturating_sub(x));
                    let start = ty * texture.width + x;
                    texture.pixels[start..start + n]
                        .copy_from_slice(&pixels[row * width..row * width + n]);
                }
            }
        }
    }

    fn paint_mesh(
        &self,
        target: &mut Target<'_>,
        pixels_per_point: f32,
        clip: [i64; 4],
        mesh: &Mesh,
    ) {
        let Some(texture) = self.textures.get(&mesh.texture_id) else {
            return;
        };
        for tri in mesh.indices.chunks_exact(3) {
            let a = &mesh.vertices[tri[0] as usize];
            let b = &mesh.vertices[tri[1] as usize];
            let c = &mesh.vertices[tri[2] as usize];
            fill_triangle(target, pixels_per_point, clip, texture, [a, b, c]);
        }
    }
}

/// Clip rectangle in whole pixels: `[min_x, min_y, max_x, max_y]`, max exclusive.
fn clip_box(rect: Rect, pixels_per_point: f32, target: &Target<'_>) -> [i64; 4] {
    let w = target.width as i64;
    let h = target.height as i64;
    let round = |v: f32| (v * pixels_per_point).round() as i64;
    [
        round(rect.min.x).clamp(0, w),
        round(rect.min.y).clamp(0, h),
        round(rect.max.x).clamp(0, w),
        round(rect.max.y).clamp(0, h),
    ]
}

fn pack(rgb: [u8; 3]) -> u32 {
    (rgb[0] as u32) << 16 | (rgb[1] as u32) << 8 | rgb[2] as u32
}

/// `src + dst * (1 - src.a)` with premultiplied `src`.
#[inline]
fn blend(dst: u32, src: [u8; 4]) -> u32 {
    let a = src[3] as u32;
    if a == 255 {
        return pack([src[0], src[1], src[2]]);
    }
    if a == 0 && src[0] == 0 && src[1] == 0 && src[2] == 0 {
        return dst;
    }
    let keep = 255 - a;
    let mix = |s: u8, d: u32| -> u32 { (s as u32 + (d * keep + 127) / 255).min(255) };
    let r = mix(src[0], dst >> 16 & 0xff);
    let g = mix(src[1], dst >> 8 & 0xff);
    let b = mix(src[2], dst & 0xff);
    r << 16 | g << 8 | b
}

/// Vertex color times texture color, both premultiplied, in gamma space.
#[inline]
fn shade(color: [f32; 4], texel: [f32; 4]) -> [u8; 4] {
    let mut out = [0u8; 4];
    for i in 0..4 {
        out[i] = (color[i] * texel[i] / 255.0).round().clamp(0.0, 255.0) as u8;
    }
    out
}

fn color_f32(c: Color32) -> [f32; 4] {
    [c.r() as f32, c.g() as f32, c.b() as f32, c.a() as f32]
}

/// One triangle edge as `e(x, y) = a * x + b * y + c` in sub-pixel units.
struct Edge {
    a: i64,
    b: i64,
    c: i64,
    /// 1 when the edge is a top or left edge, so pixels exactly on it count.
    bias: i64,
}

impl Edge {
    fn new(from: (i64, i64), to: (i64, i64)) -> Self {
        let dx = to.0 - from.0;
        let dy = to.1 - from.1;
        let top_left = dy < 0 || (dy == 0 && dx > 0);
        Self {
            a: -dy,
            b: dx,
            c: dy * from.0 - dx * from.1,
            bias: top_left as i64,
        }
    }

    #[inline]
    fn at(&self, x: i64, y: i64) -> i64 {
        self.a * x + self.b * y + self.c
    }
}

/// Intersect a clipped row with all three edges. At pixel x the inside test
/// is `at_first + x * a * SUB > 0`. Keep the same top-left bias for shared edges.
fn row_span(edges: &[Edge; 3], py: i64, mut span: Range<i64>) -> Option<Range<usize>> {
    for edge in edges {
        let at_first = edge.at(SUB / 2, py) + edge.bias;
        if at_first <= 0 {
            if edge.a <= 0 {
                return None;
            }
            span.start = span.start.max(1 + (-at_first) / (edge.a * SUB));
        } else if edge.a < 0 {
            span.end = span.end.min(1 + (at_first - 1) / (-edge.a * SUB));
        }
    }
    (span.start < span.end).then_some(span.start as usize..span.end as usize)
}

fn fill_triangle(
    target: &mut Target<'_>,
    pixels_per_point: f32,
    clip: [i64; 4],
    texture: &Texture,
    vertices: [&Vertex; 3],
) {
    let scale = pixels_per_point * SUB as f32;
    let fixed = |v: &Vertex| {
        (
            (v.pos.x * scale).round() as i64,
            (v.pos.y * scale).round() as i64,
        )
    };
    let [v0, mut v1, mut v2] = vertices;
    let p0 = fixed(v0);
    let mut p1 = fixed(v1);
    let mut p2 = fixed(v2);
    let mut area = (p1.0 - p0.0) * (p2.1 - p0.1) - (p1.1 - p0.1) * (p2.0 - p0.0);
    if area == 0 {
        return;
    }
    if area < 0 {
        std::mem::swap(&mut v1, &mut v2);
        std::mem::swap(&mut p1, &mut p2);
        area = -area;
    }

    // Pixel range whose centers may fall inside, limited to the clip box.
    let lo = |v: i64| (v - SUB / 2).div_euclid(SUB);
    let hi = |v: i64| (v - SUB / 2).div_euclid(SUB) + 2;
    let min_x = lo(p0.0.min(p1.0).min(p2.0)).max(clip[0]);
    let min_y = lo(p0.1.min(p1.1).min(p2.1)).max(clip[1]);
    let max_x = hi(p0.0.max(p1.0).max(p2.0)).min(clip[2]);
    let max_y = hi(p0.1.max(p1.1).max(p2.1)).min(clip[3]);
    if min_x >= max_x || min_y >= max_y {
        return;
    }

    // Each edge weights the opposite vertex.
    let edges = [Edge::new(p1, p2), Edge::new(p2, p0), Edge::new(p0, p1)];
    let c0 = color_f32(v0.color);
    let c1 = color_f32(v1.color);
    let c2 = color_f32(v2.color);
    let flat_color = v0.color == v1.color && v1.color == v2.color;
    let flat_uv = v0.uv == v1.uv && v1.uv == v2.uv;
    let texel = flat_uv.then(|| texture.sample(v0.uv.x, v0.uv.y));
    let solid = texel.filter(|_| flat_color).map(|t| shade(c0, t));
    if solid == Some([0; 4]) {
        return;
    }

    let inv_area = 1.0 / area as f32;
    for y in min_y..max_y {
        let py = y * SUB + SUB / 2;
        let Some(span) = row_span(&edges, py, min_x..max_x) else {
            continue;
        };
        let row = y as usize * target.width;
        let pixels = &mut target.pixels[row + span.start..row + span.end];
        if let Some(src) = solid {
            if src[3] == 255 {
                pixels.fill(pack([src[0], src[1], src[2]]));
            } else {
                for dst in pixels {
                    *dst = blend(*dst, src);
                }
            }
            continue;
        }

        let px = span.start as i64 * SUB + SUB / 2;
        let mut w0 = edges[0].at(px, py);
        let mut w1 = edges[1].at(px, py);
        for dst in pixels {
            let l0 = w0 as f32 * inv_area;
            let l1 = w1 as f32 * inv_area;
            let l2 = 1.0 - l0 - l1;
            let color = if flat_color {
                c0
            } else {
                let mut c = [0.0; 4];
                for i in 0..4 {
                    c[i] = c0[i] * l0 + c1[i] * l1 + c2[i] * l2;
                }
                c
            };
            let sample = texel.unwrap_or_else(|| {
                let u = v0.uv.x * l0 + v1.uv.x * l1 + v2.uv.x * l2;
                let v = v0.uv.y * l0 + v1.uv.y * l1 + v2.uv.y * l2;
                texture.sample(u, v)
            });
            *dst = blend(*dst, shade(color, sample));
            w0 += edges[0].a * SUB;
            w1 += edges[1].a * SUB;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::epaint::{textures::TextureOptions, ColorImage, ImageDelta};
    use eframe::egui::{pos2, vec2};

    const TEX: TextureId = TextureId::Managed(0);

    fn white_texture() -> TexturesDelta {
        let image = ColorImage::new([1, 1], Color32::WHITE);
        TexturesDelta {
            set: vec![(TEX, ImageDelta::full(image, TextureOptions::LINEAR))],
            free: vec![],
        }
    }

    fn rect_mesh(rect: Rect, color: Color32) -> ClippedPrimitive {
        let mut mesh = Mesh::with_texture(TEX);
        mesh.add_rect_with_uv(
            rect,
            Rect::from_min_max(pos2(0.0, 0.0), pos2(0.0, 0.0)),
            color,
        );
        ClippedPrimitive {
            clip_rect: Rect::EVERYTHING,
            primitive: Primitive::Mesh(mesh),
        }
    }

    fn paint(w: usize, h: usize, ppp: f32, prims: &[ClippedPrimitive]) -> Vec<u32> {
        let mut pixels = vec![0; w * h];
        let mut painter = Painter::new();
        let mut target = Target {
            pixels: &mut pixels,
            width: w,
            height: h,
        };
        painter.paint(&mut target, ppp, Color32::BLACK, prims, &white_texture());
        pixels
    }

    #[test]
    fn clipped_spans_match_individual_pixel_center_tests() {
        // Half-pixel coordinates put horizontal, vertical and sloping edges
        // on pixel centers. Include thin triangles and off-screen vertices.
        for points in [
            [(-5, 1), (19, 1), (1, 17)],
            [(1, -3), (17, 15), (1, 15)],
            [(9, -3), (10, 19), (8, 19)],
            [(3, 1), (17, 5), (-3, 12)],
        ] {
            let [a, b, c] = points.map(|(x, y)| (x * SUB / 2, y * SUB / 2));
            let edges = [Edge::new(a, b), Edge::new(b, c), Edge::new(c, a)];
            for clip in [0..10, 2..7] {
                for y in 0..10 {
                    let py = y * SUB + SUB / 2;
                    let span = row_span(&edges, py, clip.clone()).unwrap_or_default();
                    for x in 0..10 {
                        let px = x * SUB + SUB / 2;
                        let inside =
                            clip.contains(&x) && edges.iter().all(|e| e.at(px, py) + e.bias > 0);
                        assert_eq!(
                            span.contains(&(x as usize)),
                            inside,
                            "{points:?} at {x},{y}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn clipping_preserves_texture_coordinates_across_both_triangles() {
        let mut painter = Painter::new();
        let mut textures = TexturesDelta::default();
        let image = ColorImage {
            size: [4, 1],
            pixels: vec![Color32::RED, Color32::GREEN, Color32::BLUE, Color32::WHITE],
        };
        textures
            .set
            .push((TEX, ImageDelta::full(image, TextureOptions::NEAREST)));
        let mut mesh = Mesh::with_texture(TEX);
        mesh.add_rect_with_uv(
            Rect::from_min_size(pos2(0.0, 0.0), vec2(4.0, 2.0)),
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
        let prim = ClippedPrimitive {
            clip_rect: Rect::from_min_max(pos2(1.0, 0.0), pos2(3.0, 2.0)),
            primitive: Primitive::Mesh(mesh),
        };
        let mut pixels = [0; 8];
        let mut target = Target {
            pixels: &mut pixels,
            width: 4,
            height: 2,
        };
        painter.paint(&mut target, 1.0, Color32::BLACK, &[prim], &textures);
        for row in pixels.chunks_exact(4) {
            assert_eq!(row, [0, 0x00ff00, 0x0000ff, 0]);
        }
    }

    #[test]
    fn fills_exactly_the_covered_pixels() {
        let prims = [rect_mesh(
            Rect::from_min_size(pos2(1.0, 1.0), vec2(2.0, 3.0)),
            Color32::from_rgb(10, 20, 30),
        )];
        let px = paint(5, 5, 1.0, &prims);
        for y in 0..5 {
            for x in 0..5 {
                let inside = (1..3).contains(&x) && (1..4).contains(&y);
                let want = if inside { 0x0a141e } else { 0 };
                assert_eq!(px[y * 5 + x], want, "pixel {x},{y}");
            }
        }
    }

    #[test]
    fn shared_edges_are_painted_once() {
        // Half-transparent white: a pixel painted twice would come out brighter.
        let color = Color32::from_rgba_premultiplied(128, 128, 128, 128);
        let mut mesh = Mesh::with_texture(TEX);
        // A fan of triangles with diagonal shared edges.
        let center = pos2(4.3, 3.7);
        let ring = [
            pos2(0.0, 0.0),
            pos2(8.0, 0.0),
            pos2(8.0, 8.0),
            pos2(0.0, 8.0),
        ];
        mesh.vertices.push(Vertex {
            pos: center,
            uv: pos2(0.0, 0.0),
            color,
        });
        for p in ring {
            mesh.vertices.push(Vertex {
                pos: p,
                uv: pos2(0.0, 0.0),
                color,
            });
        }
        for i in 0..4u32 {
            mesh.indices.extend_from_slice(&[0, 1 + i, 1 + (i + 1) % 4]);
        }
        let prims = [ClippedPrimitive {
            clip_rect: Rect::EVERYTHING,
            primitive: Primitive::Mesh(mesh),
        }];
        let px = paint(8, 8, 1.0, &prims);
        assert!(px.iter().all(|&p| p == 0x808080), "{px:x?}");
    }

    #[test]
    fn respects_the_clip_rect() {
        let mut prim = rect_mesh(
            Rect::from_min_size(pos2(0.0, 0.0), vec2(4.0, 4.0)),
            Color32::WHITE,
        );
        prim.clip_rect = Rect::from_min_size(pos2(1.0, 1.0), vec2(2.0, 2.0));
        let px = paint(4, 4, 1.0, &[prim]);
        let lit: Vec<usize> = (0..16).filter(|&i| px[i] != 0).collect();
        assert_eq!(lit, vec![5, 6, 9, 10]);
    }

    #[test]
    fn scales_points_to_pixels() {
        let prims = [rect_mesh(
            Rect::from_min_size(pos2(1.0, 0.0), vec2(1.0, 1.0)),
            Color32::WHITE,
        )];
        let px = paint(4, 2, 2.0, &prims);
        assert_eq!(px, vec![0, 0, 0xffffff, 0xffffff, 0, 0, 0xffffff, 0xffffff]);
    }

    #[test]
    fn blends_premultiplied_over_the_background() {
        let half = Color32::from_rgba_premultiplied(0, 0, 100, 128);
        assert_eq!(blend(0xc8c8c8, half.to_array()), 0x6464c8);
        assert_eq!(blend(0x123456, [0, 0, 0, 0]), 0x123456);
        assert_eq!(blend(0x123456, [1, 2, 3, 255]), 0x010203);
    }

    #[test]
    fn samples_textures_and_applies_partial_updates() {
        let mut painter = Painter::new();
        let full = ColorImage::new([2, 1], Color32::from_rgb(255, 0, 0));
        painter.set_texture(TEX, &ImageDelta::full(full, TextureOptions::NEAREST));
        let patch = ColorImage::new([1, 1], Color32::from_rgb(0, 0, 255));
        painter.set_texture(
            TEX,
            &ImageDelta::partial([1, 0], patch, TextureOptions::NEAREST),
        );
        let texture = &painter.textures[&TEX];
        assert_eq!(texture.sample(0.25, 0.5), [255.0, 0.0, 0.0, 255.0]);
        assert_eq!(texture.sample(0.75, 0.5), [0.0, 0.0, 255.0, 255.0]);
    }
}
