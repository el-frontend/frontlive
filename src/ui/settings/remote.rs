use super::*;
use crate::mcp::MAX_CLIENTS;
use gpui_kit::component::notification::Notification;

impl SettingsView {
    pub(super) fn mcp_tab(&self, cx: &mut Context<Self>) -> Div {
        let main = &self.main;
        let remote = main.read(cx).mcp.as_ref();
        let theme = cx.theme();
        let muted = theme.muted_foreground;
        let mut body = v_flex().w_full().min_w_0().gap_3()
            .child(h_flex().w_full().justify_between().gap_3()
                .child(v_flex().flex_1().min_w_0().gap_1()
                    .child(div().font_semibold().child(tr("Control remoto por MCP", "MCP remote control")))
                    .child(div().w_full().text_xs().text_color(muted).child(tr(
                        "Solo en este Mac. Para otro equipo, usa un túnel SSH. Al apagar el servidor se revocan todas las claves.",
                        "Local to this Mac. Use an SSH tunnel for another computer. Stopping the server revokes all keys.",
                    ))))
                .child(div().flex_none().w(px(36.)).h(px(20.)).debug_selector(|| "mcp-enabled".into()).child(Switch::new("mcp-enabled").accessibility_label(tr("Servidor MCP", "MCP server"))
                    .checked(remote.is_some()).on_change(on(main, |m, enabled: &bool, window, cx| {
                        m.enable_mcp(*enabled, window, cx);
                    })))))
            .child(notice(tr(
                "Quien tenga una clave aprobada puede grabar, cambiar escenas y audio, mostrar rótulos y escribir en tus chats. Comparte una clave distinta con cada persona de confianza.",
                "Anyone with an approved key can record, change scenes and audio, show banners and post to your chats. Share a separate key with each trusted person.",
            ), cx));
        let Some(remote) = remote else { return body };
        let url = format!("http://{}/mcp", remote.server.addr);
        body = body.child(h_flex().gap_2().px_3().py_2().rounded(theme.radius).bg(theme.muted)
            .child(v_flex().flex_1().min_w_0().gap_1()
                .child(div().text_xs().text_color(muted).child("Streamable HTTP"))
                .child(div().text_sm().child(url.clone())))
            .child(Button::new("mcp-url").small().outline().label(tr("Copiar URL", "Copy URL"))
                .on_click(move |_, window, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(url.clone()));
                    window.push_notification(Notification::info(tr("URL copiada", "URL copied")), cx);
                })))
            .child(h_flex().gap_3()
                .child(v_flex().flex_1().min_w_0().gap_1()
                    .child(div().text_sm().font_semibold().child(tr("Acceso de clientes", "Client access")))
                    .child(div().w_full().text_xs().text_color(muted).child(tr(
                        "Usa la clave como token Bearer. Confirma los 6 últimos caracteres con la persona antes de aprobar. La invitación vence en 10 minutos.",
                        "Use the key as a Bearer token. Confirm the last 6 characters with the person before approving. Invitations expire in 10 minutes.",
                    ))))
                .child(Button::new("invite-mcp").debug_selector(|| "invite-mcp".into()).small().primary()
                    .label(tr("Crear y copiar clave", "Create and copy key"))
                    .disabled(remote.server.clients.len() >= MAX_CLIENTS)
                    .on_click(on(main, |m, _: &ClickEvent, window, cx| {
                        let Some(token) = m.mcp.as_mut().and_then(|r| r.server.invite()) else {
                            window.push_notification(Notification::error(tr("No se pudo crear la clave", "Could not create key")), cx);
                            return;
                        };
                        cx.write_to_clipboard(ClipboardItem::new_string(token));
                        window.push_notification(Notification::success(tr("Clave copiada al portapapeles", "Key copied to clipboard")), cx);
                        cx.notify();
                    }))));
        for client in remote.server.clients.iter().rev() {
            let id = client.id;
            let (label, action, color) = if client.waiting() {
                (tr("Solicita acceso", "Requesting access"), tr("Rechazar", "Reject"), palette::warn())
            } else if client.approved {
                (tr("Autorizado", "Approved"), tr("Revocar", "Revoke"), theme.primary)
            } else {
                (tr("Esperando conexión", "Waiting for connection"), tr("Cancelar", "Cancel"), muted)
            };
            body = body.child(
                h_flex()
                    .gap_2()
                    .py_2()
                    .border_t_1()
                    .border_color(theme.border)
                    .child(div().text_xs().text_color(muted).child(format!("#{id}  ·  …{}", client.suffix)))
                    .child(div().flex_1().min_w_0().text_sm().truncate().child(client.name.clone()))
                    .child(div().text_xs().text_color(color).child(label))
                    .when(client.waiting(), |row| {
                        row.child(
                            Button::new(("mcp-approve", id))
                                .small()
                                .primary()
                                .label(tr("Aprobar", "Approve"))
                                .debug_selector(move || format!("mcp-approve-{id}"))
                                .on_click(on(main, move |m, _: &ClickEvent, _, cx| {
                                    if let Some(remote) = &mut m.mcp {
                                        remote.server.approve(id);
                                    }
                                    cx.notify();
                                })),
                        )
                    })
                    .child(
                        Button::new(("mcp-revoke", id))
                            .small()
                            .outline()
                            .label(action)
                            .debug_selector(move || format!("mcp-revoke-{id}"))
                            .on_click(on(main, move |m, _: &ClickEvent, _, cx| {
                                if let Some(remote) = &mut m.mcp {
                                    remote.server.revoke(id);
                                }
                                cx.notify();
                            })),
                    ),
            );
        }
        body
    }
}
