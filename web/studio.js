(() => {
  const studio = document.querySelector("[data-studio]");
  if (!studio) return;
  const $ = (selector) => studio.querySelector(selector);
  const scene = $("select[data-scene]");
  const format = $("fieldset[data-format]");
  const monitors = $("[data-monitors]");
  const overlay = $("[data-overlay]");
  const title = $("[data-title]");
  const titleEditor = $("[data-title-editor]");
  const follow = $("[data-follow]");
  const followOption = $("[data-follow-option]");
  const take = $("[data-take]");
  const preview = $("[data-preview]");
  const program = $("[data-program]");
  const previewName = $("[data-preview-name]");
  const programName = $("[data-program-name]");
  const destinationOptions = [...studio.querySelectorAll("[data-destination-options] input")];
  const stream = $("[data-stream]");
  const liveState = $("[data-live-state]");
  const dual = $("[data-dual]");
  const record = $("[data-record]");
  const recordState = $("[data-record-state]");
  const mark = $("[data-mark]");
  const markers = $("[data-markers]");
  const status = $("[data-studio-status]");

  const wideScene = "img/demo-horizontal.webp";
  const tallScene = "img/demo-vertical.webp";

  const copy = {
    en: {
      simulateLive: "Simulate going live",
      stopLive: "End simulation",
      live: "On air (demo)",
      offline: "Offline",
      applied: "Preview applied to Program.",
      recording: "Recording simulation started.",
      recordingDual: "Simulating a horizontal and a vertical recording.",
      recordingStopped: "Recording simulation stopped.",
      startRecording: "Record",
      stopRecording: "Stop recording",
      markAdded: "Marker added at",
      note: "Add a note",
    },
    es: {
      simulateLive: "Simular directo",
      stopLive: "Terminar simulación",
      live: "Al aire (demo)",
      offline: "Sin emitir",
      applied: "Vista previa aplicada a Programa.",
      recording: "Simulación de grabación iniciada.",
      recordingDual: "Simulando una grabación horizontal y otra vertical.",
      recordingStopped: "Simulación de grabación detenida.",
      startRecording: "Grabar",
      stopRecording: "Detener grabación",
      markAdded: "Marcador añadido en",
      note: "Añade una nota",
    },
  };
  const messages = () => copy[document.documentElement.lang] ?? copy.en;

  let programScene = "studio";
  let programTitle = "";
  let live = false;
  let startedAt = null;
  let lastSeconds = 0;
  let clock;

  function drawScene(canvas, label, name, titleText, followsCursor = false) {
    const sceneName = scene.querySelector(`[value="${name}"]`).textContent;
    const image = canvas.querySelector("img");
    const source = monitors.dataset.format === "tall" && !followsCursor ? tallScene : wideScene;
    if (image.getAttribute("src") !== source) image.src = source;
    canvas.dataset.scene = name;
    canvas.querySelector("[data-scene-title]").textContent = name === "studio" ? "Flive" : sceneName;
    const lowerThird = canvas.querySelector(".sim-lower-third");
    lowerThird.textContent = titleText;
    lowerThird.hidden = !titleText;
    label.textContent = sceneName;
  }

  function renderMonitors() {
    const portrait = format.querySelector(":checked").value === "tall";
    monitors.dataset.format = portrait ? "tall" : "wide";
    followOption.hidden = !portrait || scene.value !== "starting";
    titleEditor.hidden = !overlay.checked;
    const followsCursor = !followOption.hidden && follow.checked;
    const previewTitle = overlay.checked ? title.value.trim() : "";
    if (!followsCursor) preview.style.removeProperty("--view-x");
    drawScene(preview, previewName, scene.value, previewTitle, followsCursor);
    drawScene(program, programName, programScene, programTitle);
    take.disabled = programScene === scene.value && programTitle === previewTitle;
  }

  function renderDestinations() {
    const count = destinationOptions.filter((input) => input.checked).length;
    if (count === 0) live = false;
    stream.disabled = count === 0;
    stream.textContent = live ? messages().stopLive : messages().simulateLive;
    liveState.textContent = live ? `${messages().live} · ${count}` : messages().offline;
    liveState.classList.toggle("is-active", live);
  }

  function elapsed() {
    return startedAt === null ? lastSeconds : Math.floor((performance.now() - startedAt) / 1000);
  }

  function timestamp(seconds) {
    const pad = (value) => String(value).padStart(2, "0");
    return `${pad(Math.floor(seconds / 60))}:${pad(seconds % 60)}`;
  }

  function tick() {
    const active = startedAt !== null;
    recordState.textContent = `${active ? (dual.checked ? "REC ×2 · " : "REC · ") : ""}${timestamp(elapsed())}`;
    recordState.classList.toggle("is-active", active);
  }

  function renderRecording() {
    const active = startedAt !== null;
    record.textContent = active ? messages().stopRecording : messages().startRecording;
    dual.disabled = active;
    mark.disabled = !active;
    for (const input of markers.querySelectorAll("input")) {
      input.placeholder = messages().note;
      input.setAttribute("aria-label", `${messages().note} · ${input.dataset.time}`);
    }
    tick();
  }

  for (const input of [scene, format, overlay, follow, stream, dual, record, ...destinationOptions]) {
    input.disabled = false;
  }

  for (const input of [scene, format, overlay, follow]) input.addEventListener("change", renderMonitors);
  title.addEventListener("input", renderMonitors);
  preview.addEventListener("pointermove", (event) => {
    if (followOption.hidden || !follow.checked) return;
    const box = preview.getBoundingClientRect();
    const percent = Math.max(0, Math.min(100, (event.clientX - box.left) * 100 / box.width));
    preview.style.setProperty("--view-x", `${percent}%`);
  });
  preview.addEventListener("pointerleave", () => preview.style.removeProperty("--view-x"));
  take.addEventListener("click", () => {
    programScene = scene.value;
    programTitle = overlay.checked ? title.value.trim() : "";
    renderMonitors();
    status.textContent = messages().applied;
  });

  for (const input of destinationOptions) input.addEventListener("change", renderDestinations);
  stream.addEventListener("click", () => {
    live = !live;
    renderDestinations();
    status.textContent = liveState.textContent;
  });

  record.addEventListener("click", () => {
    if (startedAt === null) {
      startedAt = performance.now();
      markers.replaceChildren();
      markers.hidden = true;
      clock = setInterval(tick, 250);
      status.textContent = dual.checked ? messages().recordingDual : messages().recording;
    } else {
      lastSeconds = elapsed();
      startedAt = null;
      clearInterval(clock);
      status.textContent = messages().recordingStopped;
    }
    renderRecording();
  });

  mark.addEventListener("click", () => {
    if (startedAt === null) return;
    const time = timestamp(elapsed());
    const row = document.createElement("li");
    const timeLabel = document.createElement("span");
    const note = document.createElement("input");
    timeLabel.textContent = time;
    note.type = "text";
    note.maxLength = 120;
    note.dataset.time = time;
    row.append(timeLabel, note);
    markers.append(row);
    markers.hidden = false;
    renderRecording();
    status.textContent = `${messages().markAdded} ${time}.`;
  });

  function render() {
    renderMonitors();
    renderDestinations();
    renderRecording();
  }

  document.addEventListener("flive:language", render);
  render();
})();

const mcpDemo = document.querySelector("[data-mcp-demo]");
if (mcpDemo) {
  mcpDemo.hidden = false;
  mcpDemo.addEventListener("click", (event) => {
    const action = event.target.closest("[data-mcp-next]");
    if (!action) return;
    const states = mcpDemo.querySelectorAll("[data-mcp-state]");
    for (const state of states) state.hidden = state.dataset.mcpState !== action.dataset.mcpNext;
    mcpDemo.querySelector("[data-mcp-state]:not([hidden]) button").focus();
  });
}
