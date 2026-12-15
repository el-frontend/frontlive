//! Reencuadre de una captura de pantalla. Sólo cambia la región que muestrea
//! Metal, nunca el recorte manual, la captura ni la posición de los overlays.

use crate::config::{CursorFollow, Rect, Source};
use std::time::{Duration, Instant};

#[derive(Clone, Copy)]
struct Axis {
    center: f32,
    target: f32,
    velocity: f32,
    outside_since: Option<Instant>,
}

impl Default for Axis {
    fn default() -> Self {
        Self { center: 0.5, target: 0.5, velocity: 0., outside_since: None }
    }
}

impl Axis {
    // Coordenadas relativas al área permitida por el recorte manual.
    fn step(&mut self, cursor: Option<f32>, span: f32, cfg: CursorFollow, now: Instant, dt: f32) {
        let half = span * 0.5;
        let clamp = |x: f32| x.clamp(half, 1. - half);
        self.center = clamp(self.center);
        self.target = clamp(self.target);
        let Some(cursor) = cursor else {
            self.target = self.center;
            self.velocity = 0.;
            self.outside_since = None;
            return;
        };
        let desired = clamp(cursor);
        let threshold = half * cfg.dead_zone as f32 / 100.;
        // Espera sólo hasta confirmar la intención. Al volver al centro antes
        // del plazo se cancela el movimiento, sin reproducir gestos antiguos.
        // Mientras se mueve, una trayectoria continua no vuelve a esperar el
        // retardo por cada zona atravesada. Una vez quieta, recupera la zona muerta.
        let moving = (self.target - self.center).abs() > span * 0.01 || self.velocity.abs() > span * 0.05;
        if moving && self.outside_since.is_some() {
            self.target = desired;
        } else if (cursor - self.target).abs() > threshold && desired != self.target {
            let since = *self.outside_since.get_or_insert(now);
            if now.saturating_duration_since(since) >= Duration::from_millis(cfg.delay_ms.into()) {
                self.target = desired;
            }
        } else {
            self.outside_since = None;
        }
        // Solución exacta de un muelle con amortiguación crítica por intervalo.
        // La velocidad máxima se expresa en anchos de encuadre por segundo.
        if self.center == self.target && self.velocity == 0. {
            return;
        }
        let omega = 1. / (0.015 + cfg.smoothing as f32 * 0.0011);
        let distance = self.center - self.target;
        let decay = (-omega * dt).exp();
        let v = self.velocity + omega * distance;
        let next = self.target + (distance + v * dt) * decay;
        let limit = 2.8 * span;
        self.velocity = ((self.velocity - omega * v * dt) * decay).clamp(-limit, limit);
        self.center = clamp(self.center + (next - self.center).clamp(-limit * dt, limit * dt));
        if (self.target - self.center).abs() < span * 0.0001 && self.velocity.abs() < span * 0.001 {
            self.center = self.target;
            self.velocity = 0.;
        }
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct Follow {
    x: Axis,
    y: Axis,
    last: Option<Instant>,
}

impl Follow {
    pub(super) fn update(
        &mut self,
        source: &Source,
        native: (f32, f32),
        cursor: Option<(f32, f32)>,
        now: Instant,
    ) -> bool {
        let dt = self.last.replace(now).map_or(0., |t| now.saturating_duration_since(t).as_secs_f32().min(0.05));
        let before = (self.x.center, self.y.center);
        let cfg = source.cursor_follow;
        let [left, top, right, bottom] = source.crop.uv(native);
        let (w, h) = span(source, native);
        self.x.step(cursor.map(|(x, _)| (x - left) / (right - left)), w, cfg, now, dt);
        self.y.step(cursor.map(|(_, y)| (y - top) / (bottom - top)), h, cfg, now, dt);
        before != (self.x.center, self.y.center)
    }

    pub(super) fn framing(&self, source: &Source, native: (f32, f32)) -> (Rect, [f32; 4]) {
        let [left, top, right, bottom] = source.crop.uv(native);
        let (w, h) = span(source, native);
        let u = (self.x.center - w / 2.).clamp(0., 1. - w);
        let v = (self.y.center - h / 2.).clamp(0., 1. - h);
        let x = |t| left + (right - left) * t;
        let y = |t| top + (bottom - top) * t;
        (source.rect(), [x(u), y(v), x(u + w), y(v + h)])
    }
}

/// Escala mínima que llena la caja sin deformar la imagen, más el zoom.
fn span(source: &Source, native: (f32, f32)) -> (f32, f32) {
    let (w, h) = source.crop.visible(native);
    let scale = (source.w / w).max(source.h / h) * (source.cursor_follow.zoom as f32 / 100.);
    ((source.w / (scale * w)).min(1.), (source.h / (scale * h)).min(1.))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Canvas, Crop, Scene, SourceKind};
    use crate::engine::capture::{CaptureKey, FrameSlot};
    use crate::engine::core::{CaptureSlot, RenderScene};
    use std::{collections::HashMap, sync::Arc};

    const NATIVE: (f32, f32) = (1920., 1080.);

    fn screen() -> Source {
        let mut source =
            Source::new("Screen", SourceKind::Display { display_id: 42, show_cursor: false, uuid: None }, (1080, 1920));
        source.cursor_follow.enabled = true;
        source
    }

    #[test]
    fn delay_filters_brief_excursions_and_leaving_the_monitor_holds_position() {
        let source = screen();
        let mut follow = Follow::default();
        let start = Instant::now();
        let mut step = |ms, point| follow.update(&source, NATIVE, point, start + Duration::from_millis(ms));
        assert!(!step(0, Some((0.53, 0.4))));
        assert!(!step(300, Some((0.53, 0.4))));
        assert!(!step(350, Some((0.95, 0.4))));
        assert!(!step(550, Some((0.5, 0.4))));
        assert!(!step(650, Some((0.95, 0.4))));
        assert!(!step(899, Some((0.95, 0.4))));
        assert!(step(920, Some((0.95, 0.4))));
        assert!(!step(940, None));
        assert!(!step(1400, None));
        assert!(!step(1410, Some((0.1, 0.4))));
        assert!(follow.x.center > 0.5);
        assert_eq!(follow.y.center, 0.5);
    }

    #[test]
    fn pan_is_bounded_frame_rate_independent_and_settles_at_edges() {
        let mut source = screen();
        source.cursor_follow.delay_ms = 0;
        let mut positions = Vec::new();
        for fps in [30, 60] {
            let start = Instant::now();
            let mut follow = Follow::default();
            let (span, _) = span(&source, NATIVE);
            for frame in 0..=fps * 3 {
                let before = follow.x.center;
                let tick = start + Duration::from_secs_f64(frame as f64 / fps as f64);
                let changed = follow.update(&source, NATIVE, Some((0.999, 0.2)), tick);
                assert!(follow.x.center >= before && follow.x.center <= 1. - span * 0.5);
                assert!(follow.x.center - before <= 2.8 * span / fps as f32 + 0.0001);
                if frame == fps / 2 {
                    positions.push(follow.x.center);
                }
                if frame == fps * 3 {
                    assert!(!changed);
                }
            }
            let (_, [left, top, right, bottom]) = follow.framing(&source, NATIVE);
            assert!((right - 1.).abs() < 0.00001);
            assert_eq!((top, bottom), (0., 1.));
            assert!(((right - left) * NATIVE.0 - 607.5).abs() < 0.001);
        }
        assert!((positions[0] - positions[1]).abs() < 0.01);
    }

    #[test]
    fn zoom_preserves_manual_crop_and_aspect_ratio() {
        let mut source = screen();
        source.crop = Crop { left: 320., right: 240., top: 80., bottom: 40. };
        source.cursor_follow.zoom = 200;
        let mut follow = Follow::default();
        let start = Instant::now();
        for frame in 0..100 {
            follow.update(&source, NATIVE, Some((0., 0.)), start + Duration::from_millis(frame * 33));
        }
        let (_, [left, top, right, bottom]) = follow.framing(&source, NATIVE);
        assert_eq!(left, 320. / 1920.);
        assert_eq!(top, 80. / 1080.);
        assert!(((right - left) * 1920. - 270.).abs() < 0.001);
        assert!(((bottom - top) * 1080. - 480.).abs() < 0.001);
    }

    #[test]
    fn metal_pans_a_static_screen_in_preview_and_program() {
        use crate::engine::compositor::{Compositor, MetalResources, Target};
        objc2::rc::autoreleasepool(|_| {
            let mut comp = Compositor::new(MetalResources::prepare().unwrap());
            comp.set_canvas(320, 180);
            let mut pattern = Scene::new("Negro y blanco");
            pattern.sources.push(Source::new("Negro", SourceKind::Color { rgb: 0 }, (320, 180)));
            let mut white = Source::new("Blanco", SourceKind::Color { rgb: 0xffffff }, (320, 180));
            white.x = 160.;
            pattern.sources.push(white);
            let layers = comp.compose(&pattern, |_| None);
            let raw = Arc::<FrameSlot>::default();
            raw.publish(comp.render(&layers, Target::Program).unwrap());

            let mut scene = Scene::new("Pantalla");
            let mut source = screen();
            source.set_rect((0., 0., 180., 320.));
            let key = CaptureKey::for_source(&source.kind).unwrap();
            scene.sources.push(source);
            let slots = HashMap::from([(key, CaptureSlot { raw, mask: None })]);
            let mut scene = RenderScene::resolve(&Arc::new(scene), Canvas::Vertical, (180, 320), &slots);
            comp.set_canvas(180, 320);
            assert!(scene.changed(0));
            let start = Instant::now();
            for (step, x) in [0., 1.].into_iter().enumerate() {
                for frame in 0..100 {
                    let time = start + Duration::from_millis((step as u64 * 100 + frame) * 33);
                    scene.follows.get_mut(&0).unwrap().update(&scene.layout.sources[0], (320., 180.), Some((x, 0.5)), time);
                }
                assert!(!scene.changed(0), "la captura no ha cambiado");
                let layers = scene.layers(&mut comp, 0);
                for target in [Target::Program, Target::Preview(90, 160)] {
                    let frame = comp.render(&layers, target).unwrap();
                    let read = frame.lock_read().unwrap();
                    let plane = read.plane(0).unwrap();
                    let row = plane.row(frame.height() / 2, frame.width());
                    let center = row[row.len() / 2];
                    assert!(if step == 0 { center < 24 } else { center > 225 }, "{target:?} {center}");
                }
            }
        });
    }

    #[test]
    fn only_vertical_follows_and_other_edits_preserve_motion() {
        let mut scene = Scene::new("Test");
        let mut source = screen();
        source.set_rect((0., 0., 1920., 1080.));
        source.set_geometry(Canvas::Vertical, (-1167., 0., 3414., 1920.), Crop::default());
        let key = CaptureKey::for_source(&source.kind).unwrap();
        scene.sources.push(source);
        let scene = Arc::new(scene);
        let slots = HashMap::from([(key, CaptureSlot { raw: Arc::<FrameSlot>::default(), mask: None })]);
        let main = RenderScene::resolve(&scene, Canvas::Main, (1920, 1080), &slots);
        let mut vertical = RenderScene::resolve(&scene, Canvas::Vertical, (1080, 1920), &slots);
        assert!(main.follows.is_empty());
        assert_eq!(main.layout.sources[0].rect(), (0., 0., 1920., 1080.));
        assert_eq!(vertical.layout.sources[0].rect(), (0., 0., 1080., 1920.));
        vertical.follows.get_mut(&0).unwrap().x.center = 0.7;
        let mut edited = (*scene).clone();
        edited.sources.insert(0, Source::new("Color", SourceKind::Color { rgb: 0 }, (32, 32)));
        let mut next = RenderScene::resolve(&Arc::new(edited), Canvas::Vertical, (1080, 1920), &slots);
        next.inherit_motion(Some(&vertical), Instant::now());
        assert_eq!(next.follows[&1].x.center, 0.7);
    }
}
