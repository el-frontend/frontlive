<p align="center">
  <img src="docs/icon.png" width="128" height="128" alt="Flive icon">
</p>

<h1 align="center">Flive</h1>

<p align="center">
  <b>Go live everywhere at once. Native on macOS, light on your Mac.</b><br>
  A native alternative to OBS by ElFrontend, written in Rust.
</p>

<p align="center">
  <a href="https://github.com/el-frontend/frontlive/releases"><b>Releases</b></a>
  &nbsp;·&nbsp;
  <a href="docs/GUIDE.md">Guide</a>
  &nbsp;·&nbsp;
  <a href="#mcp-remote-control">MCP remote control</a>
  &nbsp;·&nbsp;
  <a href="docs/DEVELOPMENT.md">Build from source</a>
</p>

<p align="center">
  <a href="docs/demos/flive-demo-en.mp4">
    <img src="docs/screenshot.png" alt="Watch the Flive demo with a horizontal and a vertical canvas">
  </a><br>
  <a href="docs/demos/flive-demo-en.mp4"><b>Watch the demo in English (1:37)</b></a>
</p>

## Features

- **Multistream** to YouTube, Twitch, Kick, Instagram, TikTok, X or any RTMP server. Encoded once, sent everywhere; a dropped destination reconnects on its own.
- **Horizontal and vertical at the same time**: a second 9:16 canvas with its own layout for TikTok, Instagram and YouTube Shorts. [Follow cursor](docs/GUIDE.md#follow-the-cursor) smoothly pans a screen capture in portrait while the horizontal view stays fixed.
- **Twitch and YouTube built in**: sign in and the stream key sets itself. Both chats in one panel, stream title and category without leaving the app, Twitch Enhanced Broadcasting.
- **Sources**: screen, window, camera, mic, images, video, text, countdowns, web pages and on-screen chat.
- **Overlay gallery**: animated ElFrontend presets, editable source layers, and imports from PNG, HTML or hosted widgets.
- **Camera background removal** without a green screen, on the Neural Engine.
- **[MCP remote control](#mcp-remote-control)** with in-app approval and revocation for recording, scenes, banners, audio and chat.
- **[MP4 recording](docs/GUIDE.md#recording)** with an optional second vertical MP4. Both files use the same audio mix, even when you record offline.
- **Built for long streams**: adaptive bitrate when your upload struggles, and cameras, mics and captures that recover by themselves.
- In **English and Spanish**.

## Light by design

Original Midulive benchmark against OBS Studio, streaming the same scene (4K screen, 4K camera, microphone and a web overlay):

|                    | Midulive     | OBS Studio 33 | Midulive uses |
| ------------------ | ------------ | ------------- | ------------- |
| CPU (one core)     | **27 %**     | 37 %          | 27 % less     |
| Memory             | **659 MB**   | 1,579 MB      | 58 % less     |
| GPU time           | **73 ms/s**  | 120 ms/s      | 39 % less     |
| Threads            | **46**       | 131           | 65 % less     |

<sub>Apple M4 Max. H.264 1080p30 at 6000 kbps CBR, hardware encoder, to a local RTMP server; average of 60 s. OBS Studio 33.0.3 with the OpenGL renderer; web overlay processes included.</sub>

Video never touches the CPU: capture, compositing (Metal), preview and hardware encoding (VideoToolbox) share the same GPU buffers. When nothing on screen changes, nothing is redrawn. No Electron, no Chromium, no ffmpeg.

## Install

Download a `Flive-…-macos-arm64.zip` from [Releases](https://github.com/el-frontend/frontlive/releases) when available, or [build from source](#build-from-source). Unzip the package and move **Flive** to Applications. Open it, add your stream keys in **Settings → Stream** (`⌘,`) and hold **Start Streaming**.

Requires macOS 14 or later on Apple Silicon.

## MCP remote control

Flive's built-in MCP server starts off and listens only on the local Mac. [Guía en español y ejemplos de conexión por SSH](docs/MCP.md).

1. Open **Settings → MCP**, turn on the server and click **Create and copy key**. Share a separate key privately with each operator. The full key goes to the clipboard.
2. In a native MCP client, choose **Streamable HTTP** and enter `http://127.0.0.1:47831/mcp`. Paste the key into the Bearer token field, or set the header `Authorization: Bearer <key>`. Flive rejects requests with an `Origin` header.
3. Connect the client. In Flive, click **MCP** in the top bar, confirm the last six key characters with the operator and choose **Approve** or **Reject**. The client supplies its own display name. If the initial connection times out after 30 seconds, approve the request and reconnect with the same key.
4. Try asking “Which scene is on air?” to check the connection without changing the broadcast.

**Access lasts until revoked.** Pending invitations expire after 10 minutes. Anyone with an approved key can reconnect and use all eight tools. Click **Revoke** to remove one key. Stopping the server or quitting Flive revokes all keys. Flive supports up to 12 pending and approved keys combined.

### From another computer

If the operator already has SSH access to the production Mac, run this on the operator's computer before connecting. Replace `user@production-mac` with the SSH destination.

```sh
ssh -N -o ExitOnForwardFailure=yes -L 127.0.0.1:47831:127.0.0.1:47831 user@production-mac
```

Keep the tunnel open and use the same local MCP URL. Keep the HTTP port private. When finished, revoke the key in Flive and press `Ctrl+C` to close the tunnel.

### MCP tools

Run `get_status` first and replace the example scene and banner IDs with the ones it returns.

| Tool | Example arguments | Effect |
| --- | --- | --- |
| `get_status` | `{}` | List scenes, program, preview, active scene banners, audio levels, recording and streaming status. |
| `set_recording` | `{"recording":true}` | Start local recording with the current settings, including the optional vertical MP4. Use `false` to stop both files. |
| `select_scene` | `{"scene_id":7}` | Switch to a scene. In studio mode, only the preview changes. |
| `apply_preview` | `{"scene_id":7}` | Take all pending studio edits live if the specified scene is still in preview. |
| `create_banner` | `{"scene_id":7,"format":"ticker","text":"Back in five","visible":true}` | Save a ticker, banner (`banner`) or lower third (`lower_third`) and return its ID. Lower thirds accept a `subtitle`. |
| `set_banner` | `{"scene_id":7,"banner_id":12,"visible":false}` | Show or hide a banner on both canvases and optionally update its text or subtitle. |
| `set_audio` | `{"channel":"mic","volume":0.8,"muted":false}` | Set mute or volume on an enabled `mic` or `system` channel. Volume ranges from 0 to 1.5, with 1 at 100%. |
| `send_chat` | `{"platform":"twitch","text":"Welcome!"}` | Queue a plain message as the connected Twitch or YouTube (`youtube`) account. |

In studio mode, scene and banner changes stay in preview until applied. Audio and recording changes take effect immediately. MCP cannot start or stop streaming, enable audio devices or run moderation commands.

## Build from source

```sh
git clone https://github.com/el-frontend/frontlive && cd frontlive
cargo run --release --locked
```

Signing in to Twitch or YouTube needs your own app credentials in `.env.local`: see [Development](docs/DEVELOPMENT.md#platform-credentials).

## Thanks

Based on Midulive by midudev ([original project](https://github.com/midudev/midulive)). Thanks to [OBS Studio](https://obsproject.com) and everyone who has built it over the years for paving the way.

## License

Flive is free software under the [GNU GPL v3](LICENSE), with two [additional terms](NOTICE.md):

- **Credit**: anything built from Midulive must say *"Based on Midulive by midudev"* in its About window.
- **Name and icon**: forks need their own name and icon. See [TRADEMARKS.md](TRADEMARKS.md).

Third-party notices are in [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md). Platform logos are trademarks of their owners.
