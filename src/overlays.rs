//! Biblioteca de overlays y materialización como fuentes editables de una escena.

mod presets;

pub use presets::{Builtin, preview_asset};

use crate::config::{
    BrowserSource, Canvas, Config, Effects, Layout, Rect, Scene, Source, SourceKind,
};
use crate::engine::compositor::image_size;
use crate::i18n::tr;
use anyhow::{Context as _, Result, bail, ensure};
use objc2_foundation::{NSString, NSURL};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

const HORIZONTAL: (u32, u32) = (1920, 1080);
const VERTICAL: (u32, u32) = (1080, 1920);
const MAX_IMPORT_BYTES: u64 = 96 * 1024 * 1024;
const MAX_PACKAGE_ITEMS: usize = 256;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Overlay {
    pub name: String,
    pub layers: Vec<Layer>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    name: String,
    kind: SourceKind,
    horizontal: Option<Layout>,
    vertical: Option<Layout>,
    behind: bool,
    effects: Effects,
}

impl Layer {
    fn new(
        name: impl Into<String>,
        kind: SourceKind,
        horizontal: Option<Rect>,
        vertical: Option<Rect>,
    ) -> Self {
        let layout = |(x, y, w, h)| Layout {
            x,
            y,
            w,
            h,
            crop: Default::default(),
            visible: true,
        };
        Self {
            name: name.into(),
            kind,
            horizontal: horizontal.map(layout),
            vertical: vertical.map(layout),
            behind: false,
            effects: Effects::default(),
        }
    }

    fn source(&self, canvas_sizes: [(u32, u32); 2]) -> Source {
        let mut source = Source::new(&self.name, self.kind.clone(), canvas_sizes[0]);
        source.effects = self.effects.clone();
        for (canvas, authored, layout, size) in [
            (Canvas::Main, HORIZONTAL, self.horizontal, canvas_sizes[0]),
            (Canvas::Vertical, VERTICAL, self.vertical, canvas_sizes[1]),
        ] {
            let layout = match layout {
                Some(layout) if authored == size => layout,
                Some(layout) => layout.mapped(authored, size),
                None => Layout {
                    x: 0.,
                    y: 0.,
                    w: size.0 as f32,
                    h: size.1 as f32,
                    crop: Default::default(),
                    visible: false,
                },
            };
            source.set_layout(canvas, layout);
        }
        source
    }
}

impl Overlay {
    pub fn supports(&self, canvas: Canvas) -> bool {
        self.layers.iter().any(|layer| match canvas {
            Canvas::Main => layer.horizontal.is_some_and(|layout| layout.visible),
            Canvas::Vertical => layer.vertical.is_some_and(|layout| layout.visible),
        })
    }

    pub fn image_preview(&self) -> Option<PathBuf> {
        self.layers.iter().find_map(|layer| match &layer.kind {
            SourceKind::Image { path } => Some(PathBuf::from(path)),
            _ => None,
        })
    }

    pub fn insert_layers(&self, scene: &mut Scene, canvas_sizes: [(u32, u32); 2]) {
        let background_count = self.layers.iter().filter(|layer| layer.behind).count();
        let mut sources = Vec::with_capacity(self.layers.len());
        for layer in self
            .layers
            .iter()
            .filter(|layer| layer.behind)
            .chain(self.layers.iter().filter(|layer| !layer.behind))
        {
            let mut source = layer.source(canvas_sizes);
            source.name = crate::ui::clipboard::unique_name(&source.name, |name| {
                scene
                    .sources
                    .iter()
                    .chain(&sources)
                    .any(|other: &Source| other.name == name)
            });
            sources.push(source);
        }
        let foreground = sources.split_off(background_count);
        scene.sources.splice(..0, sources);
        scene.sources.extend(foreground);
    }
}

pub fn library_dir() -> PathBuf {
    Config::path().with_file_name("overlays")
}

fn canvas_rect((width, height): (u32, u32)) -> Rect {
    (0., 0., width as f32, height as f32)
}

fn browser_layer(name: &str, url: &str, size: (u32, u32), canvas: Canvas) -> Layer {
    let kind = SourceKind::Browser(BrowserSource {
        url: url.into(),
        width: size.0,
        height: size.1,
        ..Default::default()
    });
    let rect = canvas_rect(size);
    match canvas {
        Canvas::Main => Layer::new(name, kind, Some(rect), None),
        Canvas::Vertical => Layer::new(name, kind, None, Some(rect)),
    }
}

fn browser_overlay(name: String, url: &str) -> Overlay {
    Overlay {
        name,
        layers: vec![
            browser_layer(
                tr("Widget horizontal", "Horizontal widget"),
                url,
                HORIZONTAL,
                Canvas::Main,
            ),
            browser_layer(
                tr("Widget vertical", "Vertical widget"),
                url,
                VERTICAL,
                Canvas::Vertical,
            ),
        ],
    }
}

pub fn import_url(raw: &str) -> Result<Overlay> {
    let url = raw.trim();
    let invalid = || {
        anyhow::anyhow!(tr(
            "Introduce una URL web válida con http:// o https://.",
            "Enter a valid web URL starting with http:// or https://."
        ))
    };
    if !(url.starts_with("https://") || url.starts_with("http://"))
        || url.chars().any(char::is_whitespace)
    {
        return Err(invalid());
    }
    let parsed = NSURL::URLWithString(&NSString::from_str(url)).ok_or_else(invalid)?;
    ensure!(
        parsed.host().is_some_and(|host| host.length() > 0),
        "{}",
        invalid()
    );
    Ok(browser_overlay(tr("Widget web", "Web widget").into(), url))
}

pub fn import_files(paths: &[PathBuf], library: &Path) -> Result<Overlay> {
    let [first, ..] = paths else {
        bail!(
            "{}",
            tr(
                "Selecciona un archivo o una carpeta de overlay.",
                "Choose an overlay file or folder."
            )
        );
    };
    fs::create_dir_all(library)?;
    let entry = tempfile::Builder::new()
        .prefix("import-")
        .tempdir_in(library)?;
    let mut size_budget = MAX_IMPORT_BYTES;
    let name = first
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("Overlay")
        .to_owned();
    let extension = |path: &Path| {
        path.extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase()
    };
    let overlay = if paths.len() == 1 && first.is_dir() {
        let index = ["index.html", "index.htm"]
            .into_iter()
            .find(|name| first.join(name).is_file())
            .with_context(|| {
                tr(
                    "La carpeta debe contener un archivo index.html.",
                    "The folder needs an index.html file.",
                )
            })?;
        let mut budget = (MAX_IMPORT_BYTES, MAX_PACKAGE_ITEMS);
        copy_package(first, entry.path(), &mut budget)?;
        browser_overlay(name, &entry.path().join(index).to_string_lossy())
    } else if paths.len() == 1 && matches!(extension(first).as_str(), "html" | "htm") {
        let page = entry.path().join("index.html");
        copy_file(first, &page, &mut size_budget)?;
        browser_overlay(name, &page.to_string_lossy())
    } else {
        ensure!(
            paths.len() <= 2 && paths.iter().all(|path| extension(path) == "png"),
            "{}",
            tr(
                "Selecciona uno o dos PNG, un HTML o una carpeta con index.html.",
                "Choose one or two PNGs, an HTML file or a folder with index.html."
            )
        );
        let mut overlay = Overlay {
            name,
            layers: Vec::with_capacity(paths.len()),
        };
        for file in paths {
            let fits = tr(
                "La imagen PNG no se pudo leer.",
                "The PNG image could not be read.",
            );
            ensure!(
                file.is_file() && file.metadata()?.len() <= size_budget,
                "{fits}"
            );
            let (width, height) = image_size(&file.to_string_lossy())
                .filter(|(w, h)| {
                    w.is_finite()
                        && h.is_finite()
                        && *w > 0.
                        && *h > 0.
                        && *w <= 8192.
                        && *h <= 8192.
                })
                .context(fits)?;
            let canvas = if width < height {
                Canvas::Vertical
            } else {
                Canvas::Main
            };
            ensure!(
                !overlay.supports(canvas),
                "{}",
                tr(
                    "Selecciona sólo un PNG por orientación.",
                    "Choose only one PNG per orientation."
                )
            );
            let (label, target) = match canvas {
                Canvas::Main => (
                    tr("Gráfico horizontal", "Horizontal graphic"),
                    "horizontal.png",
                ),
                Canvas::Vertical => (tr("Gráfico vertical", "Vertical graphic"), "vertical.png"),
            };
            let target = entry.path().join(target);
            copy_file(file, &target, &mut size_budget)?;
            let kind = SourceKind::Image {
                path: target.to_string_lossy().into_owned(),
            };
            overlay.layers.push(match canvas {
                Canvas::Main => Layer::new(label, kind, Some(canvas_rect(HORIZONTAL)), None),
                Canvas::Vertical => Layer::new(label, kind, None, Some(canvas_rect(VERTICAL))),
            });
        }
        overlay
    };
    let _managed_path = entry.keep();
    Ok(overlay)
}

fn copy_file(from: &Path, to: &Path, bytes_left: &mut u64) -> Result<()> {
    let metadata = from.symlink_metadata()?;
    ensure!(
        metadata.is_file(),
        "{}",
        tr(
            "Usa archivos normales en el overlay.",
            "Use regular files in the overlay."
        )
    );
    *bytes_left = bytes_left.checked_sub(metadata.len()).with_context(|| {
        tr(
            "Los archivos del overlay superan los 96 MB.",
            "The overlay files exceed 96 MB.",
        )
    })?;
    fs::copy(from, to)?;
    Ok(())
}

fn copy_package(from: &Path, to: &Path, budget: &mut (u64, usize)) -> Result<()> {
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        if entry.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        budget.1 = budget.1.checked_sub(1).with_context(|| {
            tr(
                "La carpeta del overlay tiene demasiados elementos.",
                "The overlay folder has too many items.",
            )
        })?;
        let destination = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            fs::create_dir(&destination)?;
            copy_package(&entry.path(), &destination, budget)?;
        } else {
            copy_file(&entry.path(), &destination, &mut budget.0)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn importing_both_pngs_keeps_independent_canvases_and_managed_copies() {
        let temp = tempfile::tempdir().unwrap();
        let original_horizontal = temp.path().join("Overlay horizontal.png");
        let original_vertical = temp.path().join("Overlay vertical.png");
        fs::write(
            &original_horizontal,
            preview_asset("flive/overlays/tech.png").unwrap(),
        )
        .unwrap();
        fs::write(
            &original_vertical,
            include_bytes!("../resources/overlays/tech-vertical.png"),
        )
        .unwrap();

        let library = temp.path().join("library");
        let overlay = import_files(
            &[original_horizontal.clone(), original_vertical.clone()],
            &library,
        )
        .unwrap();
        fs::remove_file(original_horizontal).unwrap();
        fs::remove_file(original_vertical).unwrap();
        assert!(overlay.supports(Canvas::Main) && overlay.supports(Canvas::Vertical));
        assert!(overlay.image_preview().unwrap().starts_with(&library));

        let mut scene = Scene::new("Live");
        overlay.insert_layers(&mut scene, [(1280, 720), (720, 1280)]);
        let [landscape, portrait] = scene.sources.as_slice() else {
            panic!("expected separate graphic layers")
        };
        assert!(landscape.layout(Canvas::Main).visible);
        assert!(!landscape.layout(Canvas::Vertical).visible);
        assert!(portrait.layout(Canvas::Vertical).visible);
        assert!(!portrait.layout(Canvas::Main).visible);
        assert_eq!(
            (
                portrait.layout(Canvas::Vertical).w,
                portrait.layout(Canvas::Vertical).h
            ),
            (720., 1280.)
        );
        assert!(scene.sources.iter().all(
            |source| matches!(&source.kind, SourceKind::Image { path } if Path::new(path).is_file())
        ));
    }

    #[test]
    fn preset_stacks_background_behind_existing_sources_and_keeps_widgets_editable() {
        let dir = tempfile::tempdir().unwrap();
        let preset = Builtin::Starting.load(dir.path()).unwrap();
        let mut scene = Scene::new("Live");
        let existing = Source::new("Existing", SourceKind::Color { rgb: 0 }, HORIZONTAL);
        scene.sources.push(existing.clone());
        preset.insert_layers(&mut scene, [HORIZONTAL, VERTICAL]);

        assert_eq!(scene.sources[2], existing);
        assert!(matches!(scene.sources[3].kind, SourceKind::Text { .. }));
        assert!(matches!(scene.sources[4].kind, SourceKind::Browser(_)));
        assert!(matches!(scene.sources[5].kind, SourceKind::Countdown(_)));
        assert!(scene.sources[5].layout(Canvas::Vertical).visible);
    }

    #[test]
    fn importing_html_folder_keeps_relative_assets() {
        let tmp = tempfile::tempdir().unwrap();
        let original = tmp.path().join("Overlay folder");
        fs::create_dir_all(original.join("assets")).unwrap();
        fs::write(
            original.join("index.html"),
            "<script src='assets/overlay.js'></script>",
        )
        .unwrap();
        fs::write(
            original.join("assets/overlay.js"),
            "document.body.dataset.loaded = 'true'",
        )
        .unwrap();
        let overlay = import_files(&[original], &tmp.path().join("library")).unwrap();
        let [horizontal, vertical] = overlay.layers.as_slice() else {
            panic!("one browser per canvas")
        };
        let (SourceKind::Browser(horizontal), SourceKind::Browser(vertical)) =
            (&horizontal.kind, &vertical.kind)
        else {
            panic!("browser sources")
        };
        assert_eq!((horizontal.width, horizontal.height), HORIZONTAL);
        assert_eq!((vertical.width, vertical.height), VERTICAL);
        assert_eq!(horizontal.url, vertical.url);
        let asset = Path::new(&horizontal.url)
            .with_file_name("assets")
            .join("overlay.js");
        assert_eq!(
            fs::read_to_string(asset).unwrap(),
            "document.body.dataset.loaded = 'true'"
        );
    }
}
