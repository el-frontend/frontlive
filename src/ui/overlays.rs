//! Selector de overlays preestablecidos e importados.

mod banners;
pub(super) use banners::set_visible as set_banner_visible;

use super::controls::{FIELD_HEIGHT, text_field};
use super::main_view::MainView;
use super::{AppIcon, clipboard, measured::Measured, palette};
use crate::config::Canvas;
use crate::i18n::tr;
use crate::overlays::{self, Builtin, Overlay};
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::dialog::{DialogClose, DialogFooter};
use gpui_kit::component::input::{InputState};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, IconName, Sizable as _, StyledExt as _, WindowExt as _,
    h_flex, v_flex,
};
use gpui_kit::prelude::*;
use gpui_kit::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Selection {
    Builtin(Builtin),
    Imported(usize),
}

struct Gallery {
    main: WeakEntity<MainView>,
    banners: Entity<banners::Panel>,
    show_banners: bool,
    selected: Selection,
    url: Entity<InputState>,
    show_url: bool,
    importing: bool,
    error: Option<String>,
}

pub(super) fn open(window: &mut Window, cx: &mut Context<MainView>) {
    open_gallery(None, window, cx);
}

pub(super) fn edit_banner(id: u64, window: &mut Window, cx: &mut Context<MainView>) {
    open_gallery(Some(id), window, cx);
}

fn open_gallery(banner: Option<u64>, window: &mut Window, cx: &mut Context<MainView>) {
    if window.has_active_dialog(cx) {
        return;
    }
    let main = cx.entity();
    let gallery = cx.new(|cx| Gallery {
        banners: cx.new(|cx| banners::Panel::new(main.clone(), banner, window, cx)),
        show_banners: banner.is_some(),
        main: main.downgrade(),
        selected: Selection::Builtin(Builtin::Tech),
        url: cx.new(|cx| InputState::new(window, cx).placeholder("https://…")),
        show_url: false,
        importing: false,
        error: None,
    });
    let body = cx.new(|_| Measured::new(gallery));
    window.open_dialog(cx, move |dialog, _, cx| {
        dialog
            .title("Overlays")
            .w(px(690.))
            .child(Measured::element(&body, cx))
            .footer(
                DialogFooter::new().child(
                    DialogClose::new()
                        .trigger(|button: Button| button.debug_selector(|| "close-overlays".into()).ghost().label(tr("Cerrar", "Close"))),
                ),
            )
    });
}

impl Gallery {
    fn import_files(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: true,
            multiple: true,
            prompt: Some(tr("Importar overlay", "Import overlay").into()),
        });
        self.importing = true;
        self.error = None;
        let library = overlays::library_dir();
        let main = self.main.clone();
        cx.notify();
        cx.spawn_in(window, async move |this, cx| {
            let result = match paths.await {
                Ok(Ok(Some(paths))) => Some(
                    cx.background_spawn(async move { overlays::import_files(&paths, &library) })
                        .await,
                ),
                Ok(Err(error)) => Some(Err(error)),
                _ => None,
            };
            let result = result.map(|result| {
                result.and_then(|overlay| {
                    main.update(cx, |main, cx| Self::register(main, overlay, cx))
                })
            });
            this.update(cx, |gallery, cx| {
                gallery.importing = false;
                if let Some(result) = result {
                    gallery.select_import(result);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn import_url(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let result = overlays::import_url(&self.url.read(cx).value()).and_then(|overlay| {
            self.main
                .update(cx, |main, cx| Self::register(main, overlay, cx))
        });
        if result.is_ok() {
            self.show_url = false;
            self.url.update(cx, |url, cx| url.set_value("", window, cx));
        }
        self.select_import(result);
        cx.notify();
    }

    fn register(main: &mut MainView, mut overlay: Overlay, cx: &mut Context<MainView>) -> usize {
        let imported = &mut main.config.overlays;
        overlay.name = clipboard::unique_name(&overlay.name, |name| {
            imported.iter().any(|entry| entry.name == name)
        });
        let index = imported.len();
        imported.push(overlay);
        main.settings_changed(cx);
        index
    }

    fn select_import(&mut self, imported: anyhow::Result<usize>) {
        match imported {
            Ok(index) => {
                self.selected = Selection::Imported(index);
                self.error = None;
            }
            Err(error) => self.error = Some(error.to_string()),
        }
    }

    fn apply(&mut self, new_scene: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(main) = self.main.upgrade() else {
            return;
        };
        let overlay = match self.selected {
            Selection::Builtin(preset) => preset.load(&overlays::library_dir()),
            Selection::Imported(index) => {
                let Some(overlay) = main.read(cx).config.overlays.get(index) else {
                    return;
                };
                Ok(overlay.clone())
            }
        };
        match overlay {
            Ok(overlay) => {
                main.update(cx, |main, cx| main.use_overlay(&overlay, new_scene, cx));
                window.close_dialog(cx);
            }
            Err(error) => {
                self.error = Some(error.to_string());
                cx.notify();
            }
        }
    }

    fn row(
        &self,
        select: Selection,
        index: usize,
        name: &str,
        detail: &str,
        preview: Option<ImageSource>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.theme();
        let selected = self.selected == select;
        let thumbnail = div()
            .flex()
            .items_center()
            .justify_center()
            .flex_none()
            .w(px(106.))
            .h(px(58.))
            .rounded(theme.radius)
            .overflow_hidden()
            .bg(palette::stage())
            .child(match preview {
                Some(preview) => img(preview).size_full().into_any_element(),
                None => AppIcon::MessagesSquare
                    .icon()
                    .with_size(px(24.))
                    .text_color(palette::accent())
                    .into_any_element(),
            });
        Button::new(("overlay-row", index))
            .ghost()
            .accessibility_label(name.to_owned())
            .w_full()
            .h(px(76.))
            .p_2()
            .rounded(theme.radius)
            .border_1()
            .border_color(if selected {
                palette::accent()
            } else {
                theme.border
            })
            .bg(if selected {
                palette::row_selected()
            } else {
                palette::panel()
            })
            .cursor_pointer()
            .on_click(cx.listener(move |gallery, _, _, cx| {
                gallery.selected = select;
                gallery.error = None;
                cx.notify();
            }))
            .child(
                h_flex().w_full().gap_3().child(thumbnail).child(
                    v_flex()
                        .gap_1()
                        .min_w_0()
                        .items_start()
                        .child(div().font_semibold().text_sm().child(name.to_owned()))
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.muted_foreground)
                                .child(detail.to_owned()),
                        ),
                ),
            )
    }
}

impl Render for Gallery {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tabs = h_flex().gap_2().children([
            (false, "overlay-presets", tr("Galería", "Gallery")),
            (true, "overlay-banners", tr("Rótulos y banners", "Titles and banners")),
        ].into_iter().map(|(banners, id, label)| {
            Button::new(id).debug_selector(move || id.into()).small()
                .map(|button| if self.show_banners == banners { button.primary() } else { button.ghost() })
                .label(label)
                .on_click(cx.listener(move |gallery, _, _, cx| {
                    gallery.show_banners = banners;
                    cx.notify();
                }))
        }));
        if self.show_banners {
            return v_flex().gap_3().child(tabs).child(self.banners.clone());
        }
        let danger = cx.theme().danger;
        let muted = cx.theme().muted_foreground;
        let Some(main) = self.main.upgrade() else {
            return v_flex();
        };
        let main = main.read(cx);
        let imported = main.config.overlays.clone();
        let vertical_enabled = main.config.vertical.enabled;
        let mut rows = v_flex().gap_2();
        for (index, preset) in Builtin::ALL.into_iter().enumerate() {
            rows = rows.child(self.row(
                Selection::Builtin(preset),
                index,
                preset.name(),
                preset.description(),
                preset.preview().map(ImageSource::from),
                cx,
            ));
        }
        if !imported.is_empty() {
            rows = rows.child(
                div()
                    .pt_1()
                    .font_semibold()
                    .child(tr("Importados", "Imported")),
            );
        }
        for (index, overlay) in imported.iter().enumerate() {
            let detail = match (
                overlay.supports(Canvas::Main),
                overlay.supports(Canvas::Vertical),
            ) {
                (true, true) => "Horizontal · Vertical",
                (false, true) => "Vertical",
                _ => "Horizontal",
            };
            rows = rows.child(self.row(
                Selection::Imported(index),
                Builtin::ALL.len() + index,
                &overlay.name,
                detail,
                overlay.image_preview().map(ImageSource::from),
                cx,
            ));
        }

        v_flex().gap_3().child(tabs)
            .child(
                h_flex().gap_2()
                    .child(Button::new("import-overlay").debug_selector(|| "import-overlay".into()).outline().small().icon(IconName::FolderOpen)
                        .label(tr("Importar archivos", "Import files")).disabled(self.importing)
                        .on_click(cx.listener(|gallery, _, window, cx| gallery.import_files(window, cx))))
                    .child(Button::new("show-overlay-url").ghost().small().icon(IconName::ExternalLink)
                        .label(tr("Añadir URL de widget", "Add widget URL")).disabled(self.importing)
                        .on_click(cx.listener(|gallery, _, window, cx| {
                            gallery.show_url = !gallery.show_url;
                            gallery.error = None;
                            if gallery.show_url {
                                gallery.url.focus_handle(cx).focus(window, cx);
                            }
                            cx.notify();
                        })))
            )
            .when(self.show_url, |view| view.child(
                h_flex().gap_2()
                    .child(div().flex_1().child(text_field(&self.url)))
                    .child(Button::new("submit-overlay-url").outline().h(FIELD_HEIGHT).label(tr("Importar URL", "Import URL"))
                        .disabled(self.importing)
                        .on_click(cx.listener(|gallery, _, window, cx| gallery.import_url(window, cx))))
            ))
            .when_some(self.error.clone(), |view, error| {
                view.child(div().text_sm().text_color(danger).child(error))
            })
            .child(rows.max_h(px(325.)).pr_1().overflow_y_scrollbar())
            .when(!vertical_enabled, |view| {
                view.child(div().text_xs().text_color(muted).child(tr(
                    "Activa el lienzo vertical en Ajustes → Vídeo para ver los overlays verticales.",
                    "Enable the vertical canvas in Settings → Video to see vertical overlays.",
                )))
            })
            .child(
                h_flex().gap_2().justify_end()
                    .child(Button::new("apply-overlay").debug_selector(|| "apply-overlay".into()).outline().small().label(tr("Añadir a escena", "Add to scene"))
                        .disabled(self.importing)
                        .on_click(cx.listener(|gallery, _, window, cx| gallery.apply(false, window, cx))))
                    .child(Button::new("create-overlay-scene").debug_selector(|| "create-overlay-scene".into()).primary().small().label(tr("Crear escena", "Create scene"))
                        .disabled(self.importing)
                        .on_click(cx.listener(|gallery, _, window, cx| gallery.apply(true, window, cx))))
            )
    }
}
