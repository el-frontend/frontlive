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
  <a href="docs/DEVELOPMENT.md">Build from source</a>
</p>

<p align="center">
  <img src="docs/screenshot.png" alt="Flive with a horizontal and a vertical canvas">
</p>

## Features

- **Multistream** to YouTube, Twitch, Kick, Instagram, TikTok, X or any RTMP server. Encoded once, sent everywhere; a dropped destination reconnects on its own.
- **Horizontal and vertical at the same time**: a second 9:16 canvas with its own layout for TikTok, Instagram and YouTube Shorts.
- **Twitch and YouTube built in**: sign in and the stream key sets itself. Both chats in one panel, stream title and category without leaving the app, Twitch Enhanced Broadcasting.
- **Sources**: screen, window, camera, mic, images, video, text, countdowns, web pages and on-screen chat.
- **Overlay gallery**: animated ElFrontend presets, editable source layers, and imports from PNG, HTML or hosted widgets.
- **Camera background removal** without a green screen, on the Neural Engine.
- **Recording** to MP4 straight from the stream, no second encode. The file stays playable even if your Mac loses power.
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
