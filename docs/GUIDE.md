# Flive guide

## Getting started

Visit the [official website](https://flive.elfrontend.com/) to get Flive for Mac, watch the presentation video or try the browser studio.

1. Open **Settings → Stream** (`⌘,`), paste the stream key of each platform and turn it on. For Twitch and YouTube, **Connect** fills it in for you.
2. Add sources with **+** in the Sources panel. Drag them in the preview to move and resize (they snap to edges and center; hold `Shift` to resize freely).
3. Hold **Start Streaming** until it fills up (or press `⇧⌘S`). Stopping works the same way.

macOS asks for camera, microphone and screen recording permission the first time each one is used.

## Scenes for horizontal and vertical

Enable the vertical canvas in **Settings → Video** and click **Separate scenes** in the Scenes panel. Flive copies the existing scenes with their vertical layouts. Use **Horizontal** and **Vertical** in that panel to switch between the two scene lists. Each canvas remembers its active scene and lets you add, edit, or remove its own sources.

## Studio mode

Turn on **Studio mode** in the top bar. Select a scene, arrange its sources or add an overlay in **Preview**. **Program** shows the applied scene used for streaming and recording. Edits stay in Preview even when you edit the same scene that is in Program.

Click **Apply changes** to send the preview to Program with the transition selected in **Controls**. With separate scene lists, this applies the canvas you are editing. Shared scenes apply to both canvases. Preview stays on that scene so you can keep editing. If you leave Studio mode with a different preview, you can apply it or return to Program. Returning restores the Program scene as it was applied, while edits to other scenes stay in the scene list.

## MCP remote control

Open **Settings → MCP**, switch the server on and choose **Create and copy key**. Configure a native Streamable HTTP client with `http://127.0.0.1:47831/mcp` and the key as a Bearer token. For another computer, use an SSH tunnel. See the [setup and tool examples in Spanish](MCP.md).

Connect within ten minutes, verify the last six key characters with the operator, then **Approve** or **Reject** in Flive. If the first connection times out, retry after approval. Each approved key grants all tools, including recording and posting as the connected chat accounts. Choose **Revoke** to remove a key or turn the server off to remove them all. In studio mode, scene and banner edits stay in preview until applied. Audio changes take effect immediately.

## Overlays

Open **Overlays** in the top bar. Choose **Create scene** for a new scene, or **Add to scene** to keep your current sources and add the overlay's layers. Use `⌘Z` to undo the addition in one step. For vertical overlays, enable the vertical canvas in **Settings → Video**.

- **ElFrontend Tech** uses the original horizontal and vertical artwork, a separate camera frame and an animated sweep. Show the prepared Screen and Camera layers from **Sources** when you want to use those devices.
- **Starting soon** combines the ElFrontend cover, an animated accent and an editable countdown. Start or pause the countdown from its source row.
- **Chat and alerts** shows messages from connected YouTube and Twitch chats and reacts to Twitch subscriptions and gifts. Use **Test alert** in the Twitch alert source settings to preview it.

**Import files** accepts one PNG, a horizontal and vertical PNG selected together, a standalone HTML file, or a folder with `index.html` and its assets. Flive saves a copy in the current profile. **Add widget URL** accepts an HTTP(S) URL for a browser overlay, including hosted alerts and widgets.

### Titles and banners

In **Overlays → Titles and banners**, choose a **Lower third** with an optional subtitle, a centered **Banner**, or a scrolling **Ticker**. Enter your text and click **Add** to save it to the current scene. Use **Show** and **Hide** for both canvases, or the eye in **Sources** for the canvas you are editing. Drag the source in each canvas to set its position independently.

Titles and banners take their background, text and accent colors from the active Flive theme.

In **Studio mode**, close Overlays to check the result in **Preview**, then click **Apply changes** to show it in **Program**.

## Recording markers

While recording, click **Mark moment** in **Controls** or press `⇧⌘M`. Flive marks the time of the latest video frame in the recording. Open **Markers** in the Controls header to review the timestamps and add optional notes, during or after the recording. Use **Open recording…** in that dialog to load a previous MP4. Keep its `.markers.json` file beside it.

## Shortcuts

| Keys | Action |
| --- | --- |
| `⇧⌘S` | Start / stop streaming |
| `⇧⌘R` | Start / stop recording |
| `⇧⌘M` | Mark a moment in the recording |
| `⌘1` … `⌘9` | Switch scene |
| `⌘,` | Settings |
| `⌘Z` / `⇧⌘Z` | Undo / redo |
| `⌘C` / `⌘V` | Copy / paste a scene or source |
| Arrows | Nudge the selected source |
| `⌘+` / `⌘-` | Chat text size |

## Destinations

| Platform | Where to find the key | Notes |
| --- | --- | --- |
| YouTube | **Connect to YouTube**, or YouTube Studio → Go live | Supports HEVC |
| Twitch | **Connect to Twitch**, or Creator Dashboard → Settings → Stream | Up to 8500 kbps. Enhanced Broadcasting optional |
| Kick | Dashboard → Settings → Stream URL & Key | Use the server URL Kick gives you |
| Instagram | instagram.com → Create → Live video | Vertical. Audio is sent at 44.1 kHz, as Instagram requires |
| TikTok | LIVE Studio / LIVE Producer | Needs RTMP access on your account; paste the server URL too |
| X | Media Studio → Producer → Sources | Requires Premium |

The **Destinations** switches work mid-stream: turning one on joins it right away, turning one off asks first and the rest keep streaming. A destination that drops retries after 1, 2, 4 and 8 s, then every 10 s.

## Vertical canvas

Turn it on in **Settings → Video** (1080×1920, 720×1280 or 4:5). It has its own position, crop and visibility for every source, and is encoded separately. In **Settings → Stream**, pick which destinations get it (Instagram and TikTok switch to it automatically). The top bar switches which canvas the preview shows and edits. You can also [record both canvases](#recording).

**YouTube horizontal and vertical at once**: **Settings → Stream → Add YouTube vertical** creates a second YouTube output with its own key. It can go out as a separate live stream (YouTube shows it in the Shorts feed) or as part of the same one: in YouTube Studio's vertical preview, choose **Encoder** and that second key, then click **Go live** once both signals arrive. Chat follows both streams in the same panel, your messages go to both and viewer counts add up.

### Follow the cursor

1. Enable **Settings → Video → Vertical canvas** and select the vertical view in the top bar.
2. Open the properties of a **Screen** source. Turn on **Vertical → Follow cursor**. The default centered 16:9 layout expands to fill the vertical canvas. For a custom layout, use **Fill vertical** to expand it or keep the existing box.
3. Move the pointer across the captured display. The vertical view pans toward it and stops at the picture edges. In studio mode, apply your changes to send them to Program.

The default **Delay** of 250 ms filters out quick excursions. **Dead zone** keeps the view still while the cursor stays near the center (30% by default). Increase **Smoothing** above the default 75% for a gentler pan. **Zoom → Auto** fills the source box without stretching the image. Higher zoom levels show a smaller area.

The manual crop limits what can appear. Moving to another monitor holds the last framing. **Show cursor** controls whether the pointer itself is visible. Tracking is off by default and only applies to Screen sources in vertical preview, streaming and recording. The main canvas and other layers keep their own framing.

## Twitch

- **Connect to Twitch** (Settings → Stream → Twitch) opens the browser to authorize Flive; no password is ever typed in the app. The stream key, chat and stream info (title, category, tags, language) appear in the side panel.
- **Enhanced Broadcasting**: Twitch picks the qualities it wants for your Mac; Flive encodes them all on the Media Engine and sends them over one connection. With **Dual Format** it also sends the vertical canvas.
- **Test mode**: Twitch receives the stream (Enhanced Broadcasting included) but doesn't publish it or notify followers. Check the result in Twitch Inspector.
- Chat moderation commands (`/ban`, `/slow`, `/raid`…) autocomplete as you type.

## YouTube

**Connect to YouTube** (Settings → Stream → YouTube) signs in with your Google account, fills in the server and key, and adds the live chat to the side panel while a stream is live.

## Chat

- Click a message to show it on stream, with its author's picture and emojis. Click it again (or its ✕ in the preview) to hide it.
- The **Chat** source shows the latest Twitch and/or YouTube messages on the canvas, in one of several styles (bubbles, panel, transparent, light) with adjustable text, colors and spacing. Without a live chat, the preview shows sample messages that never go out on stream.
- Messages removed by moderators disappear from the canvas too.

## Effects and sources

- **Effects** for any source with an image: rounded or circular mask, border, shadow and **background removal** for cameras (no green screen).
- **Scenes** switch with a cut, fade or fade through black, from 150 ms to 1.5 s.
- **Browser source**: any `http(s)` URL or local HTML file, with a transparent background and custom CSS, at 10–60 fps. In **Properties → Page**, enable **Mobile view** to request the mobile version of the site. Flive limits the CSS viewport to 390 pixels wide and scales it to your capture dimensions, such as `1080 × 1920`. The site needs to provide a mobile layout. The source only runs while visible in some scene. Page audio is not captured.
- **Screen captures leave out macOS notifications** (banners and Notification Center), so a private message never shows up on stream or in a recording. You still see them. Turn it off in Settings → General.

## Recording

`⇧⌘R` starts or stops local MP4 recording. **Settings → Recording** controls the folder, quality and codec for the main file. Choose **Same as stream** to reuse the main stream encoder.

To save a portrait copy, enable the vertical canvas under **Settings → Video**, then turn on **Settings → Recording → Second vertical MP4** before starting. **REC ×2** indicates that both files are recording. This also works offline, with the vertical preview hidden, and when starting a recording through MCP. You can use it with or without cursor tracking.

Flive saves `Flive <timestamp>.mp4` and `Flive <timestamp> - Vertical.mp4` in the same folder. Both use the same AAC audio mix. Markers belong to the main file. The vertical copy uses H.264 at the vertical stream resolution and bitrate. It shares the regular vertical stream encoder when available, otherwise it uses an additional encoder.

The MP4 is finalized every few minutes, so a crash or power cut keeps everything up to that point. Recording stops cleanly if less than 2 GB of disk space is left.

## Staying live

- **Adaptive bitrate**: if your upload can't keep up, the bitrate drops until the network recovers, then climbs back. A single slow destination drops frames without hurting the others.
- Cameras, microphones, screen and system audio captures reopen by themselves if macOS stops them or a device is unplugged. A lost encoder session is recreated without cutting the stream.
- **Pre-flight checks** warn about a muted or silent mic, a black source or a destination without a key.
- **Controls → Resync audio and video** flushes the send queues and restarts from a keyframe.
- The status bar shows GPU usage and whether compositing and encoding really run on the GPU and hardware. Click it for details and one-click fixes.

## Importing from OBS

With Flive closed:

```sh
/Applications/Flive.app/Contents/MacOS/flive --import-obs --dry-run   # preview
/Applications/Flive.app/Contents/MacOS/flive --import-obs             # import
```

Imports the active OBS profile and scene collection: canvas, encoder, bitrates, recording folder, stream service, Aitum Multistream outputs, microphone and the main canvas's scenes and sources. Your previous settings are backed up first, and a report lists anything without an equivalent. `--obs-dir <folder>` reads another OBS installation.

## Files

- Settings: `~/Library/Application Support/Flive/config.json` (permissions `600`: it holds your stream keys).
- Log: `~/Library/Logs/Flive/flive.log`.
