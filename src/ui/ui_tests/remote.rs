use super::*;
use crate::mcp::{Channel, Chat, Format, Tool};
use gpui_kit::{Modifiers, VisualTestContext, px, size};
use serde_json::json;

#[gpui_kit::test]
fn mcp_controls_program_preview_and_recording(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let mut config = test_config();
    config.video.width = 320;
    config.video.height = 180;
    config.output.record_dir = dir.path().to_str().unwrap().to_owned();
    let (handle, shell) = open_shell(cx, config);
    let main = shell.read_with(cx, |s, _| s.main().clone());
    cx.update_window(handle, |_, window, cx| {
        main.update(cx, |m, cx| {
            let original = m.config.active_scene;
            m.config.studio_program = Some(m.config.active_scene().clone());
            m.add_scene(cx);
            let scene_id = m.config.active_scene;
            assert_ne!(scene_id, original);
            m.run_tool(Tool::SelectScene { scene_id: original }, window, cx).unwrap();
            assert_eq!(m.config.active_scene, original);
            m.run_tool(Tool::SelectScene { scene_id }, window, cx).unwrap();
            let created = m
                .run_tool(
                    Tool::CreateBanner {
                        scene_id,
                        format: Format::Ticker,
                        text: "Noticias".into(),
                        subtitle: None,
                        visible: true,
                    },
                    window,
                    cx,
                )
                .unwrap();
            let banner_id = created["banner_id"].as_u64().unwrap();
            let status = m.run_tool(Tool::GetStatus {}, window, cx).unwrap();
            assert_eq!(status["program_scene_id"], original);
            assert_eq!(status["banners"][0]["format"], "ticker");
            assert_eq!(status["banners"][0]["vertical_visible"], true);
            assert!(!status.to_string().contains(dir.path().to_str().unwrap()));
            assert!(m.run_tool(Tool::ApplyPreview { scene_id: original }, window, cx).is_err());
            m.run_tool(Tool::ApplyPreview { scene_id }, window, cx).unwrap();
            assert!(m.engine.program_scene().sources[0].visible);
            m.run_tool(
                Tool::SetBanner { scene_id, banner_id, visible: false, text: Some("Resumen".into()), subtitle: None },
                window,
                cx,
            )
            .unwrap();
            assert!(m.engine.program_scene().sources[0].visible);
            assert!(Canvas::ALL.iter().all(|c| !m.source(banner_id).unwrap().layout(*c).visible));
            assert!(
                m.run_tool(Tool::SetAudio { channel: Channel::System, muted: Some(false), volume: None }, window, cx)
                    .is_err()
            );
            assert!(
                m.run_tool(Tool::SetAudio { channel: Channel::Mic, muted: Some(true), volume: Some(2.) }, window, cx)
                    .is_err()
            );
            assert!(!m.config.audio.mic_muted);
            for text in ["/ban user", "  /me hello", "hello\r\nPRIVMSG", ".timeout user"] {
                let err =
                    m.run_tool(Tool::SendChat { platform: Chat::Twitch, text: text.into() }, window, cx).unwrap_err();
                assert!(err.contains("plain chat"));
            }
            for recording in [true, true, false, false] {
                let result = m.run_tool(Tool::SetRecording { recording }, window, cx).unwrap();
                assert_eq!(result, json!({"recording":recording}));
                assert_eq!(m.engine.is_recording(), recording);
            }
            m.engine.wait_for_outputs();
            assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
            m.config.vertical.width = 180;
            m.config.vertical.height = 320;
            m.config.output.record_vertical = true;
            m.set_vertical_enabled(true, cx);
            for recording in [true, false] {
                m.run_tool(Tool::SetRecording { recording }, window, cx).unwrap();
                let status = m.run_tool(Tool::GetStatus {}, window, cx).unwrap();
                assert_eq!(status["recording_vertical"], recording);
            }
            m.engine.wait_for_outputs();
            assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 3);
            m.engine.shutdown();
        });
    })
    .unwrap();
}

#[gpui_kit::test]
#[cfg_attr(not(debug_assertions), ignore = "usa selectores de depuración")]
fn mcp_settings_manage_invites(cx: &mut TestAppContext) {
    cx.background_executor.allow_parking();
    let (handle, main) = open(cx);
    cx.simulate_window_resize(handle, size(px(1320.), px(860.)));
    let mut cx = VisualTestContext::from_window(handle, cx);
    let click = |cx: &mut VisualTestContext, id: &'static str| {
        for _ in 0..3 {
            cx.update(|window, cx| frame(window, cx));
        }
        let point = cx.debug_bounds(id).expect(id).center();
        cx.simulate_click(point, Modifiers::default());
    };
    cx.update(|window, cx| {
        main.update(cx, |m, cx| {
            assert!(m.mcp.is_none());
            settings::open_tab(m, settings::MCP_TAB, window, cx);
        })
    });
    click(&mut cx, "mcp-enabled");
    main.read_with(&cx, |m, _| assert!(m.mcp.is_some(), "should be enabled"));
    click(&mut cx, "invite-mcp");
    let (addr, token) = main.read_with(&cx, |m, cx| {
        let server = &m.mcp.as_ref().unwrap().server;
        let token = cx.read_from_clipboard().unwrap().text().unwrap();
        assert_eq!(token.len(), 64);
        assert!(token.ends_with(&server.clients[0].suffix));
        (server.addr, token)
    });
    let client = std::thread::spawn(move || {
        use crate::mcp::tests::{initialize, post};
        assert!(post(addr, &token, "", initialize()).starts_with("HTTP/1.1 200"));
        let status = post(
            addr,
            &token,
            "",
            json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"get_status"}}),
        );
        assert!(status.contains("active_scene_id"));
    });
    let start = std::time::Instant::now();
    let mut approved = false;
    while !client.is_finished() {
        cx.run_until_parked();
        if !approved && main.read_with(&cx, |m, _| m.mcp.as_ref().unwrap().server.clients[0].waiting()) {
            click(&mut cx, "mcp-approve-1");
            approved = true;
        }
        assert!(start.elapsed().as_secs() < 10);
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    client.join().unwrap();
    assert!(approved);
    click(&mut cx, "mcp-revoke-1");
    main.read_with(&cx, |m, _| assert!(m.mcp.as_ref().unwrap().server.clients.is_empty()));
    click(&mut cx, "mcp-enabled");
    main.read_with(&cx, |m, _| {
        assert!(m.mcp.is_none());
        m.engine.shutdown();
    });
}
