use super::*;
use crate::config::{Banner, BannerFormat, SourceKind};

pub(super) struct Panel {
    main: WeakEntity<MainView>,
    selected: Option<u64>,
    format: BannerFormat,
    text: Entity<InputState>,
    subtitle: Entity<InputState>,
    error: bool,
    _observe_scene: Subscription,
}

impl Panel {
    pub(super) fn new(
        main: Entity<MainView>,
        selected: Option<u64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let banner = selected.and_then(|id| main.read(cx).source(id)).and_then(|source| {
            if let SourceKind::Banner(banner) = source.kind { Some(banner) } else { None }
        }).unwrap_or_default();
        Self {
            _observe_scene: cx.observe(&main, |_, _, cx| cx.notify()),
            main: main.downgrade(),
            selected,
            format: banner.format,
            text: cx.new(|cx| InputState::new(window, cx).default_value(banner.text)),
            subtitle: cx.new(|cx| InputState::new(window, cx).default_value(banner.subtitle)),
            error: false,
        }
    }

    fn edit(&mut self, id: Option<u64>, banner: Banner, window: &mut Window, cx: &mut Context<Self>) {
        self.selected = id;
        self.format = banner.format;
        self.text.update(cx, |input, cx| input.set_value(banner.text, window, cx));
        self.subtitle.update(cx, |input, cx| input.set_value(banner.subtitle, window, cx));
        self.error = false;
        cx.notify();
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut banner = Banner {
            format: self.format,
            text: self.text.read(cx).value().to_string(),
            subtitle: if self.format == BannerFormat::LowerThird {
                self.subtitle.read(cx).value().to_string()
            } else {
                String::new()
            },
        };
        banner.sanitize();
        if banner.text.is_empty() {
            self.error = true;
            self.text.focus_handle(cx).focus(window, cx);
            cx.notify();
            return;
        }
        let Some(main) = self.main.upgrade() else { return };
        let id = main.update(cx, |main, cx| {
            if let Some(id) = self.selected {
                let Some(source) = main.source_mut(id) else { return None };
                if source.kind != SourceKind::Banner(banner.clone()) {
                    source.kind = SourceKind::Banner(banner.clone());
                    main.scene_changed(cx);
                }
                return Some(id);
            }
            let name = clipboard::unique_name(banner.format.label(), |name| {
                main.config.active_scene().sources.iter().any(|source| source.name == name)
            });
            let mut source = main.config.new_source(name, SourceKind::Banner(banner.clone()));
            set_visible(&mut source, false);
            let id = source.id;
            main.config.active_scene_mut().sources.push(source);
            main.scene_changed(cx);
            Some(id)
        });
        if let Some(id) = id {
            self.edit(Some(id), banner, window, cx);
        }
    }

    fn toggle(&self, id: u64, cx: &mut Context<Self>) {
        self.main.update(cx, |main, cx| {
            if let Some(source) = main.source_mut(id) {
                set_visible(source, !is_visible(source));
                main.scene_changed(cx);
            }
        }).ok();
    }
}

fn is_visible(source: &crate::config::Source) -> bool {
    Canvas::ALL.into_iter().any(|canvas| source.layout(canvas).visible)
}

pub(in crate::ui) fn set_visible(source: &mut crate::config::Source, visible: bool) {
    for canvas in Canvas::ALL {
        let mut layout = source.layout(canvas);
        layout.visible = visible;
        source.set_layout(canvas, layout);
    }
}

fn field(label: &'static str, id: &'static str, input: &Entity<InputState>) -> Div {
    v_flex().min_w_0().flex_1().gap_1()
        .child(div().text_sm().child(label))
        .child(div().debug_selector(move || id.into()).child(text_field(input)))
}

impl Render for Panel {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(main) = self.main.upgrade() else { return v_flex() };
        let main = main.read(cx);
        let scene = main.config.active_scene();
        let is_studio = main.config.studio_program.is_some();
        let theme = cx.theme().clone();
        let muted = theme.muted_foreground;
        let mut list = v_flex().gap_1();
        let mut has_banners = false;
        for source in scene.sources.iter().rev() {
            let SourceKind::Banner(banner) = &source.kind else { continue };
            has_banners = true;
            let (id, banner) = (source.id, banner.clone());
            let visible = is_visible(source);
            let selected = self.selected == Some(id);
            list = list.child(
                h_flex().gap_3().px_3().py_2().rounded(theme.radius)
                    .bg(if selected { theme.primary.opacity(0.14) } else { theme.muted })
                    .child(AppIcon::Megaphone.icon().small().text_color(theme.primary))
                    .child(v_flex().flex_1().min_w_0().gap_0p5()
                        .child(div().text_sm().font_semibold().truncate().child(banner.text.clone()))
                        .child(div().text_xs().text_color(muted).child(banner.format.label())))
                    .child(Button::new(("edit-banner", id)).ghost().small()
                        .label(tr("Editar", "Edit"))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.edit(Some(id), banner.clone(), window, cx);
                        })))
                    .child(Button::new(("toggle-banner", id)).debug_selector(|| "toggle-banner".into()).small()
                        .map(|b| if visible { b.ghost() } else { b.outline() })
                        .icon(if visible { IconName::EyeOff } else { IconName::Eye })
                        .label(if visible { tr("Ocultar", "Hide") } else { tr("Mostrar", "Show") })
                        .on_click(cx.listener(move |this, _, _, cx| this.toggle(id, cx)))),
            );
        }
        v_flex().gap_3()
            .child(h_flex().justify_between().gap_2()
                .child(div().min_w_0().truncate().font_semibold().child(scene.name.clone()))
                .when(self.selected.is_some(), |view| view.child(
                    Button::new("new-banner").outline().small().icon(IconName::Plus).label(tr("Nuevo", "New"))
                        .on_click(cx.listener(|this, _, window, cx| this.edit(None, Banner::default(), window, cx))),
                )))
            .when(has_banners, |view| view.child(list.max_h(px(185.)).pr_1().overflow_y_scrollbar()))
            .when(!has_banners, |view| {
                view.child(div().text_sm().text_color(muted).child(tr(
                    "Los rótulos que prepares para esta escena aparecerán aquí.",
                    "Titles you prepare for this scene will appear here.",
                )))
            })
            .child(v_flex().gap_3().rounded(theme.radius).border_1().border_color(theme.border).p_3()
                .when(self.selected.is_none(), |view| view.child(h_flex().gap_2().children(
                    BannerFormat::ALL.into_iter().map(|format| {
                        Button::new(("banner-format", format as usize)).small()
                            .debug_selector(move || format!("banner-format-{}", format as usize))
                            .map(|button| if self.format == format { button.primary() } else { button.outline() })
                            .label(format.label())
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.format = format;
                                cx.notify();
                            }))
                    }),
                )))
                .child(h_flex().items_end().gap_2()
                    .child(field(tr("Texto", "Text"), "banner-text", &self.text))
                    .when(self.format == BannerFormat::LowerThird, |view| {
                        view.child(field(tr("Subtítulo (opcional)", "Subtitle (optional)"), "banner-subtitle", &self.subtitle))
                    }))
                .when(self.error, |view| view.child(div().text_sm().text_color(theme.danger)
                    .child(tr("Escribe el texto del rótulo.", "Enter the banner text."))))
                .child(h_flex().justify_end().child(
                    Button::new("save-banner").debug_selector(|| "save-banner".into()).primary().small()
                        .label(if self.selected.is_some() { tr("Guardar cambios", "Save changes") } else { tr("Añadir", "Add") })
                        .on_click(cx.listener(|this, _, window, cx| this.save(window, cx))),
                )))
            .when(is_studio, |view| view.child(div().text_xs().text_color(muted).child(tr(
                "Los cambios se quedan en Vista previa hasta que pulses Aplicar cambios.",
                "Changes stay in Preview until you click Apply changes.",
            ))))
    }
}
