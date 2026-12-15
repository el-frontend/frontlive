//! Puente entre MCP y las mismas operaciones que usa la interfaz local.
use super::*;
use crate::config::{Banner, BannerFormat};
use crate::mcp::{Channel, Chat, Event, Format, Server, Tool};
use serde_json::{Value, json};

pub(in crate::ui) struct Remote {
    pub server: Server,
    _requests: Task<()>,
}

impl MainView {
    pub(in crate::ui) fn enable_mcp(&mut self, enabled: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !enabled {
            self.mcp = None;
        } else if self.mcp.is_none() {
            let (server, requests) = match Server::start() {
                Ok(pair) => pair,
                Err(error) => {
                    window.push_notification(
                        Notification::error(error.to_string())
                            .title(tr("No se pudo iniciar MCP", "Could not start MCP")),
                        cx,
                    );
                    return;
                }
            };
            let task = cx.spawn_in(window, async move |this, cx| {
                while let Ok(request) = requests.recv().await {
                    if this
                        .update_in(cx, |m, window, cx| {
                            let Some(remote) = &mut m.mcp else { return };
                            match remote.server.dispatch(request) {
                                Some(Event::Pending) => {
                                    window.push_notification(
                                        Notification::info(tr(
                                            "Solicitud de acceso en Ajustes → MCP",
                                            "Access request in Settings → MCP",
                                        )),
                                        cx,
                                    );
                                    cx.notify();
                                }
                                Some(Event::Run(tool, request)) => request.complete(m.run_tool(tool, window, cx)),
                                None => {}
                            }
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            });
            self.mcp = Some(Remote { server, _requests: task });
        }
        cx.notify();
    }

    fn remote_status(&self) -> Value {
        let audio = &self.config.audio;
        let scenes: Vec<_> = self.config.scenes.iter().map(|s| json!({"id":s.id,"name":s.name})).collect();
        let banners: Vec<_> = self
            .config
            .active_scene()
            .sources
            .iter()
            .filter_map(|source| {
                let SourceKind::Banner(banner) = &source.kind else { return None };
                let format = match banner.format {
                    BannerFormat::Banner => "banner",
                    BannerFormat::Ticker => "ticker",
                    BannerFormat::LowerThird => "lower_third",
                };
                Some(json!({"id":source.id, "format":format, "text":banner.text, "subtitle":banner.subtitle,
                "visible":source.visible,"vertical_visible":source.layout(Canvas::Vertical).visible}))
            })
            .collect();
        json!({
            "recording":self.engine.is_recording(),"recording_vertical":self.stats.recording_vertical,
            "streaming":self.engine.is_streaming(),
            "studio":self.in_studio_mode(),"pending":self.studio_pending(),
            "active_scene_id":self.config.active_scene,"program_scene_id":self.engine.program_scene().id,
            "scenes":scenes,"banners":banners,
            "mic":{"enabled":audio.mic_enabled,"muted":audio.mic_muted,"volume":audio.mic_volume},
            "system":{"enabled":audio.system_enabled,"muted":audio.system_muted,"volume":audio.system_volume}
        })
    }

    pub(in crate::ui) fn run_tool(
        &mut self,
        tool: Tool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<Value, &'static str> {
        match tool {
            Tool::GetStatus {} => Ok(self.remote_status()),
            Tool::SetRecording { recording } => {
                if recording != self.engine.is_recording() {
                    self.toggle_record(window, cx);
                }
                if recording != self.engine.is_recording() {
                    return Err("Recording state did not change. Check Flive.");
                }
                Ok(json!({"recording":recording}))
            }
            Tool::SelectScene { scene_id } => {
                if !self.config.scenes.iter().any(|scene| scene.id == scene_id) {
                    return Err("Unknown scene");
                }
                self.select_scene(scene_id, cx);
                Ok(json!({"active_scene_id":scene_id,"preview_only":self.in_studio_mode()}))
            }
            Tool::ApplyPreview { scene_id } => {
                if !self.in_studio_mode() || self.config.active_scene != scene_id {
                    return Err("Not in studio mode or preview changed");
                }
                self.apply_studio_scene(cx);
                Ok(json!({"program_scene_id":self.engine.program_scene().id}))
            }
            Tool::SetAudio { channel, muted, volume } => {
                if muted.is_none() && volume.is_none() || volume.is_some_and(|v| !(0.0..=1.5).contains(&v)) {
                    return Err("Set muted and/or volume between 0 and 1.5");
                }
                let a = &mut self.config.audio;
                let (enabled, mute, level, slider) = match channel {
                    Channel::Mic => (a.mic_enabled, &mut a.mic_muted, &mut a.mic_volume, &self.mic_slider),
                    Channel::System => {
                        (a.system_enabled, &mut a.system_muted, &mut a.system_volume, &self.system_slider)
                    }
                };
                if !enabled {
                    return Err("Enable the channel locally first");
                }
                if let Some(v) = muted {
                    *mute = v;
                }
                if let Some(v) = volume {
                    *level = v;
                    slider.update(cx, |s, cx| s.set_value(v, window, cx));
                }
                let result = json!({"muted":*mute,"volume":*level});
                self.audio_changed(cx);
                Ok(result)
            }
            Tool::SendChat { platform, text } => {
                let text = text.trim();
                let limit = match platform {
                    Chat::Youtube => 200,
                    Chat::Twitch => 500,
                };
                if text.is_empty()
                    || text.starts_with(['/', '.'])
                    || text.chars().any(char::is_control)
                    || text.chars().count() > limit
                {
                    return Err("Only plain chat messages within the platform limit are allowed");
                }
                let queued = match platform {
                    Chat::Twitch => self.twitch.update(cx, |t, cx| t.send_chat(text, cx)),
                    Chat::Youtube => self.youtube.update(cx, |y, cx| y.send_message(text, cx)),
                };
                if !queued {
                    return Err("Chat is unavailable or its queue is full");
                }
                Ok(json!({"queued":true}))
            }
            Tool::CreateBanner { scene_id, format, text, subtitle, visible } => {
                if scene_id != self.config.active_scene {
                    return Err("Active scene changed");
                }
                let format = match format {
                    Format::Banner => BannerFormat::Banner,
                    Format::Ticker => BannerFormat::Ticker,
                    Format::LowerThird => BannerFormat::LowerThird,
                };
                let scene = self.config.active_scene();
                if scene.sources.iter().filter(|s| matches!(s.kind, SourceKind::Banner(_))).count() >= 64 {
                    return Err("Banner limit reached. Reuse a banner with set_banner.");
                }
                let banner = checked_banner(format, text, subtitle.unwrap_or_default())?;
                let name = clipboard::unique_name(format.label(), |name| scene.sources.iter().any(|s| s.name == name));
                let mut source = self.config.new_source(name, SourceKind::Banner(banner));
                crate::ui::overlays::set_banner_visible(&mut source, visible);
                let id = source.id;
                self.config.active_scene_mut().sources.push(source);
                self.scene_changed(cx);
                Ok(json!({"banner_id":id,"visible":visible,"preview_only":self.in_studio_mode()}))
            }
            Tool::SetBanner { scene_id, banner_id, visible, text, subtitle } => {
                if scene_id != self.config.active_scene {
                    return Err("Active scene changed");
                }
                let source = self.source_mut(banner_id).ok_or("Unknown banner")?;
                let SourceKind::Banner(banner) = &mut source.kind else { return Err("Not a banner") };
                *banner = checked_banner(
                    banner.format,
                    text.unwrap_or_else(|| banner.text.clone()),
                    subtitle.unwrap_or_else(|| banner.subtitle.clone()),
                )?;
                crate::ui::overlays::set_banner_visible(source, visible);
                self.scene_changed(cx);
                Ok(json!({"banner_id":banner_id,"visible":visible,"preview_only":self.in_studio_mode()}))
            }
        }
    }
}

fn checked_banner(format: BannerFormat, text: String, subtitle: String) -> Result<Banner, &'static str> {
    let limit = if format == BannerFormat::Ticker { 200 } else { 100 };
    if text.trim().is_empty()
        || text.chars().count() > limit
        || subtitle.chars().count() > 100
        || format != BannerFormat::LowerThird && !subtitle.is_empty()
        || text.chars().chain(subtitle.chars()).any(char::is_control)
    {
        return Err("Invalid banner text or subtitle");
    }
    let mut banner = Banner { format, text, subtitle };
    banner.sanitize();
    Ok(banner)
}
