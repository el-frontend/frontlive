//! Rótulos de directo. La GPU mueve las capas y recorta el cintillo.

use super::*;
use crate::config::{Banner, BannerFormat};
use std::time::Duration;

pub(in crate::engine) const BANNER_ENTRANCE: Duration = Duration::from_millis(280);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BannerPalette {
    pub background: u32,
    pub foreground: u32,
    pub subtitle: u32,
    pub accent: u32,
}

impl Default for BannerPalette {
    fn default() -> Self {
        Self { background: 0x181B21, foreground: 0xE6E8EE, subtitle: 0x8B93A7, accent: 0xFC5F01 }
    }
}

impl Compositor {
    pub(super) fn compose_banner(&mut self, source: &Source, banner: &Banner, elapsed: Duration, layers: &mut Vec<Layer>) {
        self.note_size(source.id, (source.w, source.h));
        let palette = self.banner_palette;
        let detail = ImageDetail::Banner { foreground: palette.foreground, subtitle: palette.subtitle };
        let Some(text) = self.cached(source, detail, |this| {
            this.rasterize_card_pooled(&caption(banner, palette)?)
        }) else { return };
        let t = (elapsed.as_secs_f32() / BANNER_ENTRANCE.as_secs_f32()).min(1.);
        let progress = 1. - (1. - t).powi(3);
        let opacity = source.opacity * progress;
        let (w, h) = (source.w, source.h);
        let (x, y) = (source.x, source.y + (1. - progress) * h * 0.42);
        let radius = (h * 0.14).min(w * 0.5);
        layers.push(solid((x, y, w, h), palette.background, opacity * 0.96, radius));
        let stripe = (h * 0.075).min(w * 0.18);
        let pad = (h * 0.24).min(w * 0.22);
        let left = x + pad;
        let inner = w - pad * 2.;
        layers.push(solid((x, y + h * 0.20, stripe, h * 0.60), palette.accent, opacity, stripe / 2.));

        let (tw, th) = (text.buffer.width() as f32, text.buffer.height() as f32);
        let fit = |scale: f32| (tw * scale, th * scale);
        if banner.format == BannerFormat::Ticker {
            let (tw, th) = fit(h * 0.48 / th);
            let distance = tw + (inner * 0.28).max(h * 1.8);
            let travelled = elapsed.as_secs_f32() * h * 1.65;
            let mut offset = (inner * 0.10 - travelled).rem_euclid(distance) - distance;
            while offset < inner {
                let start = offset.max(0.);
                let end = (offset + tw).min(inner);
                if end > start {
                    layers.push(glyphs(
                        text.clone(),
                        (left + start, y + (h - th) / 2., end - start, th),
                        opacity,
                        [(start - offset) / tw, 0., (end - offset) / tw, 1.],
                    ));
                }
                offset += distance;
            }
        } else {
            let two_lines = banner.format == BannerFormat::LowerThird && !banner.subtitle.is_empty();
            let text_height = if two_lines { 0.70 } else { 0.50 };
            let (tw, th) = fit((h * text_height / th).min(inner / tw));
            let x = if banner.format == BannerFormat::Banner { x + (w - tw) / 2. } else { left };
            layers.push(glyphs(text, (x, y + (h - th) / 2., tw, th), opacity, FULL_REGION));
        }
    }
}

fn caption(banner: &Banner, palette: BannerPalette) -> Option<Card> {
    let bold = LineFont::system(48., true, None)?;
    let title = line_block(&banner.text, &bold, palette.foreground)?;
    let (tw, th) = (title.extent.size.width.ceil(), title.extent.size.height.ceil());
    if banner.format != BannerFormat::LowerThird || banner.subtitle.is_empty() {
        return Some(Card::text(title));
    }
    let regular = LineFont::system(30., false, None)?;
    let subtitle = line_block(&banner.subtitle, &regular, palette.subtitle)?;
    let (sw, sh) = (subtitle.extent.size.width.ceil(), subtitle.extent.size.height.ceil());
    Some(Card {
        size: (tw.max(sw), th + sh + 4.),
        fills: Vec::new(),
        images: Vec::new(),
        texts: vec![(title, CGPoint::new(0., sh + 4.)), (subtitle, CGPoint::new(0., 0.))],
        shadow: 0.,
    })
}

fn solid((x, y, w, h): crate::config::Rect, rgb: u32, opacity: f32, radius: f32) -> Layer {
    Layer {
        content: LayerContent::Color(rgb),
        x, y, w, h, opacity,
        region: FULL_REGION,
        fx: LayerFx {
            shape: Some(Shape { w, h, radius, border: 0., border_rgb: 0 }),
            ..LayerFx::default()
        },
    }
}

fn glyphs(text: std::rc::Rc<Raster>, (x, y, w, h): crate::config::Rect, opacity: f32, region: [f32; 4]) -> Layer {
    Layer {
        content: LayerContent::Frame(LayerFrame::Raster(text)),
        x, y, w, h, opacity, region,
        fx: LayerFx::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticker_scrolls_inside_its_source_on_both_canvases() {
        let Some(metal) = MetalResources::prepare() else { return };
        let mut comp = Compositor::new(metal);
        let banner = Banner {
            format: BannerFormat::Ticker,
            text: "Noticias del directo · ".repeat(6),
            ..Banner::default()
        };
        for size in [(1280, 720), (720, 1280)] {
            comp.set_canvas(size.0, size.1);
            let source = Source::new("Cintillo", SourceKind::Banner(banner.clone()), size);
            let ticker = |comp: &mut Compositor, elapsed| {
                let mut layers = Vec::new();
                comp.compose_banner(&source, &banner, elapsed, &mut layers);
                assert!(layers.len() >= 3);
                let mut positions = Vec::new();
                for layer in &layers[2..] {
                    assert!(layer.x >= source.x && layer.x + layer.w <= source.x + source.w);
                    assert!(layer.region[0] >= 0. && layer.region[2] <= 1.);
                    positions.push((layer.x, layer.region));
                }
                assert!(comp.render(&layers, Target::Program).is_some());
                positions
            };
            let first = ticker(&mut comp, BANNER_ENTRANCE);
            let second = ticker(&mut comp, Duration::from_secs(1));
            assert_ne!(first, second);
        }
    }
}
