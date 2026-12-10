use super::{HORIZONTAL, Layer, Overlay, VERTICAL, canvas_rect};
use crate::config::{
    BrowserSource, ChatFeed, Countdown, CountdownStyle, Mask, Rect, SourceKind, TwitchAlertStyle,
};
use crate::engine::devices;
use crate::i18n::tr;
use anyhow::Result;
use std::io::Write;
use std::path::Path;

const TECH_HORIZONTAL: &[u8] = include_bytes!("../../resources/overlays/tech-horizontal.png");
const TECH_VERTICAL: &[u8] = include_bytes!("../../resources/overlays/tech-vertical.png");
const WEBCAM: &[u8] = include_bytes!("../../resources/overlays/webcam-frame.png");
const STARTING: &[u8] = include_bytes!("../../resources/overlays/starting.png");
const SIGNAL: &[u8] = include_bytes!("../../resources/overlays/signal.html");

const ACCENT: u32 = 0xFC5F01;
const INK: u32 = 0x100E0D;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Builtin {
    Tech,
    Starting,
    Chat,
}

impl Builtin {
    pub const ALL: [Self; 3] = [Self::Tech, Self::Starting, Self::Chat];

    pub fn name(self) -> &'static str {
        match self {
            Self::Tech => "ElFrontend Tech",
            Self::Starting => tr("Empezamos pronto", "Starting soon"),
            Self::Chat => tr("Chat y alertas", "Chat and alerts"),
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Tech => tr(
                "Pantalla y cámara enmarcadas, con un brillo animado.",
                "Framed screen and camera with an animated glow.",
            ),
            Self::Starting => tr(
                "Cuenta atrás editable con una señal animada.",
                "Editable countdown with an animated signal.",
            ),
            Self::Chat => tr(
                "Mensajes de YouTube y Twitch y alertas de suscripción de Twitch.",
                "Messages from YouTube and Twitch, with Twitch subscription alerts.",
            ),
        }
    }

    pub fn preview(self) -> Option<&'static str> {
        match self {
            Self::Tech => Some("flive/overlays/tech.png"),
            Self::Starting => Some("flive/overlays/starting.png"),
            Self::Chat => None,
        }
    }

    pub fn load(self, library: &Path) -> Result<Overlay> {
        let dir = library.join("presets-v1");
        std::fs::create_dir_all(&dir)?;
        let layers = match self {
            Self::Tech => tech(&dir)?,
            Self::Starting => starting(&dir)?,
            Self::Chat => chat(&dir)?,
        };
        Ok(Overlay {
            name: self.name().into(),
            layers,
        })
    }
}

pub fn preview_asset(path: &str) -> Option<&'static [u8]> {
    match path {
        "flive/overlays/tech.png" => Some(TECH_HORIZONTAL),
        "flive/overlays/starting.png" => Some(STARTING),
        _ => None,
    }
}

/// Los recursos compilados quedan disponibles aunque se ejecute fuera del checkout.
fn asset(dir: &Path, file: &str, contents: &[u8]) -> Result<String> {
    let path = dir.join(file);
    if !path.is_file() {
        let mut temporary = tempfile::NamedTempFile::new_in(dir)?;
        temporary.write_all(contents)?;
        temporary.persist(path.clone())?;
    }
    Ok(path.to_string_lossy().into_owned())
}

fn image(
    dir: &Path,
    file: &str,
    contents: &[u8],
    name: &str,
    horizontal: Option<Rect>,
    vertical: Option<Rect>,
) -> Result<Layer> {
    let kind = SourceKind::Image {
        path: asset(dir, file, contents)?,
    };
    Ok(Layer::new(name, kind, horizontal, vertical))
}

fn background() -> Layer {
    let mut layer = Layer::new(
        tr("Fondo", "Background"),
        SourceKind::Color { rgb: INK },
        Some(canvas_rect(HORIZONTAL)),
        Some(canvas_rect(VERTICAL)),
    );
    layer.behind = true;
    layer
}

fn signal(dir: &Path, horizontal: Rect, vertical: Rect) -> Result<Layer> {
    let url = asset(dir, "signal.html", SIGNAL)?;
    let kind = SourceKind::Browser(BrowserSource {
        url,
        width: 960,
        height: 32,
        fps: 24,
        ..Default::default()
    });
    Ok(Layer::new(
        tr("Brillo animado", "Animated glow"),
        kind,
        Some(horizontal),
        Some(vertical),
    ))
}

fn tech(dir: &Path) -> Result<Vec<Layer>> {
    let mut artwork = image(
        dir,
        "tech-horizontal.png",
        TECH_HORIZONTAL,
        tr("Marco horizontal", "Horizontal frame"),
        Some(canvas_rect(HORIZONTAL)),
        None,
    )?;
    // El PNG horizontal tiene el interior opaco. Las capturas se componen encima.
    artwork.behind = true;
    let vertical_artwork = image(
        dir,
        "tech-vertical.png",
        TECH_VERTICAL,
        tr("Marco vertical", "Vertical frame"),
        None,
        Some(canvas_rect(VERTICAL)),
    )?;

    let mut display = Layer::new(
        tr("Pantalla", "Screen"),
        SourceKind::Display {
            display_id: devices::main_display_id(),
            show_cursor: true,
            uuid: None,
        },
        Some((36., 111., 1848., 943.)),
        Some((35., 138., 1010., 1550.)),
    );
    let mut camera = Layer::new(
        tr("Cámara", "Camera"),
        SourceKind::Camera {
            device_id: String::new(),
        },
        Some((1440., 658., 386., 350.)),
        Some((646., 1444., 360., 326.)),
    );
    camera.effects.mask = Mask::Rounded;
    camera.effects.radius = 26.;
    // Los huecos aparecen preparados en Fuentes. El usuario decide cuándo mostrar cada dispositivo.
    for layer in [&mut display, &mut camera] {
        for layout in layer.horizontal.iter_mut().chain(layer.vertical.iter_mut()) {
            layout.visible = false;
        }
    }

    Ok(vec![
        background(),
        artwork,
        display,
        camera,
        vertical_artwork,
        image(
            dir,
            "webcam-frame.png",
            WEBCAM,
            tr("Marco de cámara", "Camera frame"),
            Some((1423., 646., 420., 384.)),
            Some((630., 1432., 394., 360.)),
        )?,
        signal(dir, (77., 91., 1120., 36.), (52., 92., 976., 32.))?,
    ])
}

fn starting(dir: &Path) -> Result<Vec<Layer>> {
    let mut cover = image(
        dir,
        "starting.png",
        STARTING,
        tr("Portada de ElFrontend", "ElFrontend cover"),
        Some(canvas_rect(HORIZONTAL)),
        Some((36., 450., 1008., 568.)),
    )?;
    cover.behind = true;

    let countdown = Countdown {
        style: CountdownStyle {
            size: 84.,
            rgb: 0xFFFFFF,
            bg_rgb: INK,
            bg_opacity: 0.9,
            end_text: tr("¡En directo!", "Live now!").into(),
            ..Default::default()
        },
        auto_start: false,
        ..Default::default()
    };
    Ok(vec![
        background(),
        cover,
        Layer::new(
            tr("Título", "Title"),
            SourceKind::Text {
                text: tr("Empezamos pronto", "Starting soon").into(),
                size: 78.,
                rgb: 0xFFFFFF,
            },
            None,
            Some((156., 294., 768., 110.)),
        ),
        signal(dir, (570., 759., 780., 34.), (150., 1100., 780., 30.))?,
        Layer::new(
            tr("Cuenta atrás", "Countdown"),
            SourceKind::Countdown(countdown),
            Some((735., 811., 450., 160.)),
            Some((315., 1200., 450., 160.)),
        ),
    ])
}

fn chat(dir: &Path) -> Result<Vec<Layer>> {
    let feed = ChatFeed {
        size: 38.,
        bg_rgb: INK,
        name_rgb: Some(ACCENT),
        ..Default::default()
    };
    let alerts = TwitchAlertStyle {
        bg_rgb: INK,
        ..Default::default()
    };
    Ok(vec![
        signal(dir, (1328., 460., 536., 24.), (64., 1130., 952., 32.))?,
        Layer::new(
            tr("Chat", "Chat"),
            SourceKind::ChatFeed(feed),
            Some((1328., 487., 536., 539.)),
            Some((64., 1170., 952., 554.)),
        ),
        Layer::new(
            tr("Alertas de Twitch", "Twitch alerts"),
            SourceKind::TwitchAlerts(alerts),
            Some((355., 65., 1210., 230.)),
            Some((48., 210., 984., 235.)),
        ),
    ])
}
