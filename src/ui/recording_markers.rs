//! Consulta de los marcadores de un MP4 y edición de notas.

use super::controls::text_field;
use super::main_view::MainView;
use super::{format_clock, measured::Measured};
use crate::engine::{Engine, recorder::RecordingMarkers};
use crate::i18n::tr;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::dialog::{DialogClose, DialogFooter};
use gpui_kit::component::input::InputState;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{ActiveTheme as _, Disableable as _, IconName, Sizable as _, StyledExt as _, WindowExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::*;
use std::sync::Arc;

struct MarkerList {
    engine: Engine,
    book: Option<Arc<RecordingMarkers>>,
    note: Entity<InputState>,
    selected: Option<usize>,
    opening: bool,
    error: Option<String>,
    _observe_marks: Subscription,
}

pub(super) fn format_position(millis: u64) -> String {
    format!("{}.{:03}", format_clock(millis / 1000), millis % 1000)
}

pub(super) fn open(engine: &Engine, window: &mut Window, cx: &mut Context<MainView>) {
    if window.has_active_dialog(cx) {
        return;
    }
    let main = cx.entity();
    let engine = engine.clone();
    let list = cx.new(|cx| MarkerList {
        book: engine.recording_markers(),
        engine,
        note: cx.new(|cx| InputState::new(window, cx)),
        selected: None,
        opening: false,
        error: None,
        _observe_marks: cx.observe(&main, |_, _, cx| cx.notify()),
    });
    let body = cx.new(|_| Measured::new(list));
    window.open_dialog(cx, move |dialog, _, cx| {
        dialog.title(tr("Marcadores de grabación", "Recording markers")).w(px(625.))
            .child(Measured::element(&body, cx))
            .footer(DialogFooter::new().child(DialogClose::new().trigger(|button: Button| {
                button.ghost().label(tr("Cerrar", "Close"))
            })))
    });
}

impl MarkerList {
    fn open_video(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(tr("Abrir grabación", "Open recording").into()),
        });
        self.opening = true;
        self.error = None;
        let engine = self.engine.clone();
        cx.notify();
        cx.spawn_in(window, async move |this, cx| {
            let result = match paths.await {
                Ok(Ok(Some(paths))) => paths.into_iter().next().map(Ok),
                Ok(Err(error)) => Some(Err(error)),
                _ => None,
            };
            let result = match result {
                Some(Ok(video)) => Some(cx.background_spawn(async move {
                    anyhow::ensure!(
                        video.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("mp4")),
                        tr("Selecciona una grabación MP4.", "Select an MP4 recording."),
                    );
                    let video = std::fs::canonicalize(video)?;
                    match engine.recording_markers().filter(|book| {
                        book.video() == video
                            || std::fs::canonicalize(book.video()).is_ok_and(|current| current == video)
                    }) {
                        Some(book) => Ok(book),
                        None => RecordingMarkers::open(video).map(Arc::new),
                    }
                }).await),
                Some(Err(error)) => Some(Err(error)),
                None => None,
            };
            this.update(cx, |list, cx| {
                list.opening = false;
                match result {
                    Some(Ok(book)) => {
                        list.book = Some(book);
                        list.selected = None;
                    }
                    Some(Err(error)) => list.error = Some(format!("{error:#}")),
                    None => {}
                }
                cx.notify();
            }).ok();
        }).detach();
    }

    fn save_note(&mut self, cx: &mut Context<Self>) {
        let (Some(book), Some(index)) = (&self.book, self.selected) else { return };
        match book.set_note(index, &self.note.read(cx).value()) {
            Ok(()) => {
                self.selected = None;
                self.error = None;
            }
            Err(error) => self.error = Some(format!("{error:#}")),
        }
        cx.notify();
    }
}

impl Render for MarkerList {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let muted = theme.muted_foreground;
        let danger = theme.danger;
        let name = self.book.as_ref().and_then(|book| book.video().file_name())
            .map(|name| name.to_string_lossy().into_owned());
        let entries = self.book.as_ref().map(|book| book.entries()).unwrap_or_default();
        let empty = if self.book.is_some() {
            tr("Esta grabación aún no tiene marcadores.", "This recording has no markers yet.")
        } else {
            tr("Abre una grabación MP4 para ver sus marcadores.", "Open an MP4 recording to see its markers.")
        };
        let has_entries = !entries.is_empty();
        let rows = entries.into_iter().enumerate().map(|(index, entry)| {
            let editing = self.selected == Some(index);
            let position = format_position(entry.position_ms);
            let has_note = !entry.note.is_empty();
            h_flex().gap_3().px_3().py_2().rounded(theme.radius).bg(theme.muted)
                .child(div().flex_none().text_sm().font_family(theme.mono_font_family.clone()).child(position))
                .child(div().flex_1().min_w_0().text_sm().child(entry.note.clone()))
                .child(Button::new(("marker-note", index)).ghost().small()
                    .debug_selector(move || format!("marker-note-{index}"))
                    .label(if has_note { tr("Editar nota", "Edit note") } else { tr("Añadir nota", "Add note") })
                    .disabled(editing || self.opening)
                    .on_click(cx.listener(move |list, _, window, cx| {
                        list.selected = Some(index);
                        list.error = None;
                        list.note.update(cx, |input, cx| input.set_value(entry.note.clone(), window, cx));
                        list.note.focus_handle(cx).focus(window, cx);
                        cx.notify();
                    })))
        }).collect::<Vec<_>>();

        v_flex().gap_3()
            .child(h_flex().justify_between().gap_2()
                .child(div().min_w_0().truncate().text_sm().font_semibold().child(name.unwrap_or_default()))
                .child(Button::new("open-marker-video").outline().small().icon(IconName::FolderOpen)
                    .label(tr("Abrir grabación…", "Open recording…"))
                    .disabled(self.opening)
                    .on_click(cx.listener(|list, _, window, cx| list.open_video(window, cx)))))
            .when(has_entries, |view| view.child(v_flex().gap_2().children(rows).max_h(px(305.)).pr_1().overflow_y_scrollbar()))
            .when(!has_entries, |view| view.child(div().text_sm().text_color(muted).child(empty)))
            .when(self.selected.is_some(), |view| view.child(
                v_flex().gap_2()
                    .child(div().text_sm().child(tr("Nota del marcador", "Marker note")))
                    .child(div().debug_selector(|| "recording-marker-note".into()).child(text_field(&self.note)))
                    .child(h_flex().justify_end().gap_2()
                        .child(Button::new("cancel-marker-note").ghost().small().label(tr("Cancelar", "Cancel"))
                            .on_click(cx.listener(|list, _, _, cx| {
                                list.selected = None;
                                list.error = None;
                                cx.notify();
                            })))
                        .child(Button::new("save-marker-note").primary().small().label(tr("Guardar nota", "Save note"))
                            .debug_selector(|| "save-marker-note".into())
                            .disabled(self.opening)
                            .on_click(cx.listener(|list, _, _, cx| list.save_note(cx))))),
            ))
            .when_some(self.error.clone(), |view, error| view.child(div().text_sm().text_color(danger).child(error)))
    }
}
