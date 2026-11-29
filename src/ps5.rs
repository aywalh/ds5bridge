//! Embedded DualSense artwork and a quiet blue halo, with live input overlays.
use crate::{decode::*, ipc::Status};
use eframe::egui::{self, pos2, vec2, Color32, Painter, Rect, Shape, Stroke, TextureHandle};

const BODY: &[u8] = include_bytes!("../assets/PS5-Bridge-controller.png");
const CONTROLS: &[u8] = include_bytes!("../assets/PS5-Bridge-controls.png");

fn texture(p: &Painter, name: &'static str, bytes: &[u8]) -> TextureHandle {
    let id = egui::Id::unique(name);
    if let Some(t) = p.ctx().data_mut(|data| data.get_temp::<TextureHandle>(id)) {
        return t;
    }
    let im = image::load_from_memory(bytes)
        .expect("embedded DualSense PNG")
        .into_rgba8();
    let color = egui::ColorImage::from_rgba_unmultiplied(
        [im.width() as usize, im.height() as usize],
        im.as_raw(),
    );
    let t = p
        .ctx()
        .load_texture(name, color, egui::TextureOptions::LINEAR);
    p.ctx().data_mut(|data| data.insert_temp(id, t.clone()));
    t
}

fn glow(p: &Painter, area: Rect) {
    let id = egui::Id::unique("dualsense-blue-halo");
    let cached = p.ctx().data_mut(|data| data.get_temp::<TextureHandle>(id));
    let t = cached.unwrap_or_else(|| {
        let mut rgba = Vec::with_capacity(256 * 256 * 4);
        for y in 0..256 {
            for x in 0..256 {
                let d = ((x as f32 - 127.5) / 127.5).powi(2) + ((y as f32 - 127.5) / 127.5).powi(2);
                let alpha = ((-3.4 * d).exp() * (1.0 - d).max(0.0) * 145.0).round() as u8;
                rgba.extend_from_slice(&[66, 105, 230, alpha]);
            }
        }
        let t = p.ctx().load_texture(
            "dualsense-blue-halo",
            egui::ColorImage::from_rgba_unmultiplied([256, 256], &rgba),
            egui::TextureOptions::LINEAR,
        );
        p.ctx().data_mut(|data| data.insert_temp(id, t.clone()));
        t
    });
    let r = Rect::from_center_size(
        area.center() + vec2(0.0, area.height() * 0.12),
        vec2(area.width() * 1.20, area.height() * 1.28),
    );
    p.image(
        t.id(),
        r,
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
        Color32::WHITE,
    );
}

fn part(p: &Painter, texture: &TextureHandle, slot: usize, center: egui::Pos2, scale: f32, color: Color32) {
    let uv = Rect::from_min_max(pos2(slot as f32 / 10., 0.), pos2((slot + 1) as f32 / 10., 1.));
    p.image(texture.id(), Rect::from_center_size(center, vec2(128., 128.) * scale), uv, color);
}

pub fn paint(p: &Painter, area: Rect, status: &Status) {
    let p = &p.with_clip_rect(area.intersect(p.clip_rect()));
    glow(p, area);
    let k = (area.width() / 576.0).min(area.height() / 500.0) * 0.91;
    let origin = area.center() - vec2(288.0, 250.0) * k;
    // Coordinates below refer to the original 800 Ã— 600 capture.
    let at = |x: f32, y: f32| origin + vec2(x - 112.0, y - 20.0) * k;
    let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    let body = texture(p, "dualsense-body", BODY);
    p.image(
        body.id(),
        Rect::from_min_size(origin, vec2(576.0, 500.0) * k),
        uv,
        Color32::WHITE,
    );
    let home = at(400., 295.);
    p.circle_filled(home, 16. * k, Color32::from_rgb(39, 41, 43));
    p.circle_filled(home + vec2(0., 0.8 * k), 14.4 * k, Color32::from_rgb(20, 22, 24));
    let controls = texture(p, "ps5-bridge-controls", CONTROLS);
    // A disconnected device always has neutral controls.
    let pad = if status.controller != 0 {
        status.pad
    } else {
        Pad::default()
    };
    let on = |bit| pad.buttons & bit != 0;
    let white = Color32::from_rgb(244, 247, 255);
    let ring = |x, y, radius| {
        let c = at(x, y);
        p.circle_filled(c, (radius + 6.0) * k, Color32::from_white_alpha(18));
        p.circle_filled(c, radius * k, white);
    };
    for (x, y, bit) in [
        (560.0, 190.0, Y),
        (598.0, 228.0, B),
        (560.0, 265.0, A),
        (522.0, 228.0, X),
    ] {
        if on(bit) {
            ring(x, y, 15.0);
            let c = at(x, y);
            let r = 6.7 * k;
            let st = Stroke::new(1.5 * k, Color32::from_rgb(32, 35, 42));
            match bit {
                Y => {
                    p.add(Shape::closed_line(
                        vec![
                            c + vec2(0.0, -r),
                            c + vec2(r, r * 0.75),
                            c + vec2(-r, r * 0.75),
                        ],
                        st,
                    ));
                }
                B => {
                    p.circle_stroke(c, r, st);
                }
                A => {
                    p.line_segment([c + vec2(-r, -r), c + vec2(r, r)], st);
                    p.line_segment([c + vec2(-r, r), c + vec2(r, -r)], st);
                }
                _ => {
                    p.rect_stroke(
                        Rect::from_center_size(c, vec2(r * 1.7, r * 1.7)),
                        0.0,
                        st,
                        egui::StrokeKind::Inside,
                    );
                }
            }
        }
    }
    for (x, y, bit) in [
        (238.0, 198.0, UP),
        (269.0, 228.0, RIGHT),
        (238.0, 258.0, DOWN),
        (208.0, 228.0, LEFT),
    ] {
        if on(bit) {
            p.rect_filled(
                Rect::from_center_size(at(x, y), vec2(23.0, 26.0) * k),
                6.0 * k,
                white,
            );
        }
    }
    for (x, bit) in [(278.0, BACK), (521.0, START)] {
        if on(bit) {
            p.rect_filled(
                Rect::from_center_size(at(x, 170.0), vec2(10.0, 22.0) * k),
                5.0 * k,
                white,
            );
        }
    }
    if on(GUIDE) {
        ring(400.0, 295.0, 10.0);
    }
    for (i, (x, value)) in [(235., pad.lt), (562., pad.rt)].into_iter().enumerate() {
        if value > 0 {
            let center = at(x, 96.);
            let clip = Rect::from_min_max(at(x - 64., 124. - 57. * value as f32 / 255.), at(x + 64., 160.));
            part(&p.with_clip_rect(clip.intersect(p.clip_rect())), &controls, 2 + i, center + vec2(0., value as f32 / 255. * 2. * k), k, white);
        }
    }
    for (i, (x, bit)) in [(240., LB), (556., RB)].into_iter().enumerate() {
        if on(bit) { part(p, &controls, 4 + i, at(x, 147.), k, white); }
    }
    for (i, (x, dx, dy, bit)) in [
        (315.0, pad.lx, pad.ly, LS),
        (482.0, pad.rx, pad.ry, RS),
    ].into_iter().enumerate() {
        if dx != 0.0 || dy != 0.0 || on(bit) {
            let center = at(x, 299.0);
            p.circle_filled(center, 26.0 * k, Color32::from_rgb(10, 12, 15));
            let moved = center + vec2(dx.clamp(-1.0, 1.0), -dy.clamp(-1.0, 1.0)) * 12.0 * k;
            part(p, &controls, i, moved, k, Color32::WHITE);
            if on(bit) {
                p.circle_filled(moved, 20.0 * k, white);
                p.circle_stroke(
                    moved,
                    13.0 * k,
                    Stroke::new(1.5 * k, Color32::from_gray(55)),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn live_feedback_and_disconnect_render_consistently() {
        use super::*;
        fn vertices(status: Status) -> Vec<(f32, f32, Color32)> {
            let ctx = egui::Context::default();
            let area = Rect::from_min_size(pos2(0., 0.), vec2(576., 500.));
            let mut output = ctx.run_ui(egui::RawInput { screen_rect: Some(area), ..Default::default() }, |ui| {
                let painter = ui.ctx().layer_painter(egui::LayerId::background());
                paint(&painter, area, &status);
            });
            output.textures_delta.clear();
            ctx.tessellate(output.shapes, output.pixels_per_point).into_iter().flat_map(|primitive| {
                if let egui::epaint::Primitive::Mesh(mesh) = primitive.primitive {
                    mesh.vertices.into_iter().map(|v| {
                        assert!(v.pos.x.is_finite() && v.pos.y.is_finite());
                        (v.pos.x, v.pos.y, v.color)
                    }).collect()
                } else { Vec::new() }
            }).collect()
        }
        let neutral = vertices(Status::default());
        let pressed = Pad { buttons: A | B | X | Y | UP | RIGHT | LB | RB | LS | RS | GUIDE | BACK | START,
            lt: 128, rt: 255, lx: 0.8, ly: -0.5, rx: -0.7, ry: 1.0 };
        assert_ne!(vertices(Status { controller: 1, pad: pressed, ..Default::default() }), neutral);
        assert_eq!(vertices(Status { controller: 0, pad: pressed, ..Default::default() }), neutral);
    }

    #[test]
    fn embedded_artwork_has_transparency() {
        for bytes in [super::BODY, super::CONTROLS] {
            let image = image::load_from_memory(bytes).unwrap().into_rgba8();
            assert!(image.pixels().any(|p| p[3] == 0));
            assert!(image.pixels().any(|p| p[3] == 255));
        }
    }
}
