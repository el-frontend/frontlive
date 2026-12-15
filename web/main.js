const REPO = "el-frontend/frontlive";

const ES = {
  skip: "Saltar al contenido",
  announcement: "Novedades de Flive",
  announcementDetail: "Modo Estudio, dos MP4 y control por MCP",
  nav: "Secciones",
  navFeatures: "Producto",
  navTry: "Prueba el estudio",
  navDemo: "Video",
  navFaq: "Preguntas",
  menuLabel: "Menú",
  language: "Idioma",
  getFlive: "Obtener Flive",
  getMac: "Obtén Flive para Mac",
  byline: "Creado por",
  heroLineOne: "Un directo.",
  heroLineTwo: "Dos formatos.",
  heroLead: "Emite y graba en horizontal y vertical al mismo tiempo desde un estudio nativo para Mac.",
  heroDualCanvas: "Horizontal y vertical a la vez",
  heroTakeScene: "De Vista previa a Programa",
  heroFollowCursor: "Seguimiento del cursor en vertical",
  heroVideoDescription: "Vista previa silenciosa de Flive. Una escena se muestra en horizontal y vertical y pasa de Vista previa a Programa. Una ilustración muestra cómo el encuadre vertical sigue el cursor y el horizontal permanece fijo.",
  heroPlayPreview: "Reproducir",
  heroPausePreview: "Pausar",
  practiceLabel: "Demo interactiva",
  practiceTitle: "Ensaya tu próximo directo",
  practiceCopy: "Elige una escena, aplícala a Programa y prueba el encuadre vertical. Luego simula una emisión o una grabación y marca un momento para la edición.",
  requirements: "macOS 14+ con Apple Silicon · Gratis y de código abierto",
  watchDemo: "Ver la demo",
  simulation: "Simulación",
  sceneLabel: "Escena",
  sceneStarting: "Empezamos pronto",
  sceneStudio: "En el estudio",
  sceneBreak: "En pausa",
  formatLabel: "Formato de vista previa",
  previewLabel: "Vista previa",
  programLabel: "Programa",
  overlayToggle: "Mostrar rótulo",
  titleText: "Texto del rótulo",
  followToggle: "Seguir cursor",
  takeScene: "Aplicar a Programa",
  destinations: "Destinos",
  offline: "Sin emitir",
  simulateLive: "Simular directo",
  dualToggle: "Incluir MP4 vertical",
  startRecording: "Grabar",
  markMoment: "Marcar momento",
  platformsTitle: "Emite en",
  workflowsTitle: "Del montaje al corte final",
  workflowPrepare: "Prepara la próxima escena",
  workflowPrepareCopy: "Monta tu escena en Vista previa. Lleva a Programa las fuentes y los gráficos animados cuando estén listos.",
  workflowBroadcast: "Pon el directo en marcha",
  workflowBroadcastCopy: "Envía cada formato a sus destinos. Sigue el chat de Twitch y YouTube desde un mismo panel.",
  workflowRecord: "Llévate dos versiones",
  workflowRecordCopy: "Guarda un MP4 horizontal y otro vertical. Marca los momentos que quieras editar.",
  videoSection: "Video de presentación",
  demoTitle: "Flive en acción",
  demoCopy: "Mira Flive en uso, desde preparar la siguiente escena hasta grabar una copia vertical y controlar el estudio desde un cliente MCP.",
  backTry: "Probar el estudio interactivo",
  demoMeta: "Español · 1:56 · Subtítulos",
  featuresTitle: "Explora el estudio",
  guideLink: "Leer la guía de Flive",
  workflowsLabel: "Flujos de producción",
  tabProduction: "Preparar",
  tabBroadcast: "Emitir",
  tabRecording: "Grabar",
  tabControl: "Controlar",
  menuProduction: "Escenas, modo Estudio y overlays",
  menuBroadcast: "Destinos, chat y alertas",
  menuRecording: "Dos formatos y marcadores",
  menuControl: "Control remoto por MCP",
  studioTitle: "Edita en Vista previa. Aplica a Programa.",
  studioCopy: "Prepara la próxima escena o cambia una fuente mientras la actual sigue al aire. Aplica los cambios a ambos lienzos cuando estén listos.",
  studioLink: "Guía del modo Estudio",
  overlaysAlt: "Galería de overlays en Flive",
  overlayTitle: "Galería de overlays animados",
  overlayCopy: "Empieza con un diseño de ElFrontend, una cuenta regresiva, chat o alertas. Importa PNG, HTML o un widget web y edita sus capas.",
  bannerTitle: "Títulos, banners y cintillos",
  bannerCopy: "Anima rótulos inferiores, banners centrados y texto en movimiento. Adoptan el tema de Flive y puedes colocarlos por separado en cada lienzo.",
  sourceTitle: "Fuentes y efectos",
  sourceCopy: "Combina pantallas, ventanas, cámaras, micrófonos, audio del sistema, texto, archivos y páginas web. Añade transiciones y elimina el fondo con el Neural Engine.",
  streamTitle: "Varios destinos, dos lienzos",
  streamCopy: "Envía cada formato a distintas plataformas y cambia sus destinos durante el directo. YouTube admite salidas horizontal y vertical independientes.",
  broadcastLink: "Configurar destinos",
  routingAlt: "Ejemplo de salida horizontal para YouTube y Twitch y salida vertical para TikTok e Instagram",
  dualAlt: "Salidas horizontal y vertical de una misma producción",
  connectTitle: "Twitch y YouTube integrados",
  connectCopy: "Conecta tus cuentas para configurar las claves y reunir ambos chats en un panel. Edita los datos del directo de Twitch, haz pruebas y usa Enhanced Broadcasting con Dual Format.",
  chatTitle: "Chat y alertas en pantalla",
  chatCopy: "Muestra el chat o destaca un mensaje con su avatar y emojis. Añade alertas de suscripciones y regalos de Twitch.",
  reliableTitle: "Pensado para directos largos",
  reliableCopy: "La tasa de bits adaptable, la reconexión automática y la recuperación de capturas te mantienen al aire. Oculta las notificaciones de macOS de la captura de pantalla.",
  recordTitle: "Dos MP4 en una toma",
  recordCopy: "Guarda el lienzo horizontal y el vertical al mismo tiempo, con la misma mezcla de audio. Puedes grabar ambos sin conexión.",
  recordingLink: "Configurar la grabación doble",
  cursorTitle: "Sigue el cursor en vertical",
  cursorCopy: "El lienzo vertical sigue el cursor y el horizontal se mantiene fijo. Ajusta el zoom, el retardo, la zona muerta y el suavizado.",
  markersTitle: "Marcadores y notas",
  markersCopy: "Pulsa ⇧⌘M para marcar un momento. Añade notas mientras grabas o vuelve a abrir el MP4 y sus marcadores después.",
  recordSafety: "Recuperación de segmentos",
  recordSafetyCopy: "Flive finaliza el MP4 por segmentos para conservar el material ya guardado si se interrumpe la grabación.",
  mcpTitle: "Control remoto por MCP",
  mcpCopy: "Un cliente MCP autorizado puede controlar la grabación, las escenas, los banners, el audio y el chat. Aprueba y revoca el acceso desde Flive.",
  mcpLink: "Guía de configuración de MCP",
  mcpAlt: "Ajustes de Flive para aprobar clientes MCP",
  mcpApproval: "Acceso para clientes autorizados",
  mcpApprovalCopy: "Activa el servidor y emite una clave para cada operador. Revisa solicitudes en Flive y revoca el acceso desde el mismo panel.",
  mcpSimulate: "Simular una solicitud de acceso",
  mcpPending: "El cliente de prueba solicita acceso.",
  mcpApprove: "Aprobar",
  mcpReject: "Rechazar",
  mcpApproved: "Acceso de prueba aprobado.",
  mcpRevoke: "Revocar acceso",
  mcpRejected: "Solicitud de prueba rechazada.",
  mcpRevoked: "Acceso de prueba revocado.",
  mcpReset: "Reiniciar simulación",
  mcpPreview: "Cambios en Vista previa",
  mcpPreviewCopy: "El modo Estudio mantiene los cambios remotos de escenas y banners en Vista previa hasta que se aplican a Programa.",
  obsTitle: "Trae tu configuración de OBS",
  obsCopy: "Importa el perfil activo de OBS y su colección de escenas, con las fuentes compatibles y los destinos de Aitum Multistream.",
  perfTitle: "Ligero en tu Mac",
  perfCopy: "Flive está escrito en Rust para Apple Silicon. Metal compone tus escenas y VideoToolbox codifica en el Media Engine de tu Mac.",
  perfLink: "Cómo reduce Flive el uso de recursos",
  buffersTitle: "Búferes de video compartidos",
  buffersCopy: "La captura, la composición, la vista previa y la codificación comparten búferes de GPU.",
  framesTitle: "Menos trabajo al dibujar",
  framesCopy: "Flive omite las escenas que siguen iguales y pausa la vista previa al ocultar la ventana.",
  encodeTitle: "Codificación compartida",
  encodeCopy: "Los destinos compatibles reciben el mismo video codificado para cada formato.",
  faqTitle: "Antes de salir al aire",
  faqMac: "¿En qué Mac funciona Flive?",
  faqMacAnswer: "Flive funciona en Macs con Apple Silicon y macOS 14 o posterior. La app está disponible en español e inglés.",
  faqAccounts: "¿Necesito una cuenta para probar esta página?",
  faqAccountsAnswer: "El estudio web usa escenas, destinos y grabaciones simuladas. Puedes usarlo sin iniciar sesión ni conceder permisos a tus dispositivos.",
  faqBoth: "¿Puedo grabar los dos formatos sin conexión?",
  faqBothAnswer: "Sí. Activa el lienzo vertical y el segundo MP4 en Flive. La grabación guarda ambos archivos localmente con la misma mezcla de audio.",
  faqCode: "¿Flive es gratis y de código abierto?",
  faqCodeAnswer: "Sí. Flive está disponible bajo la licencia GNU GPL v3. Descarga una versión cuando esté publicada o compílala desde el repositorio.",
  build: "Compilar desde el código",
  releases: "Ver versiones",
  footerNav: "Enlaces del proyecto",
  footerProject: "Proyecto",
  footerLegal: "Legal",
  licenseLink: "Licencia",
  termsLink: "Términos adicionales",
  trademarksLink: "Marcas",
  thirdParty: "Licencias de terceros",
  credit: "Basado en Midulive de midudev",
  trademarks: "Los logos de las plataformas son marcas de sus propietarios.",
  closeVideo: "Cerrar video",
  videoLabel: "Video de presentación de Flive",
  videoError: "No se pudo cargar el video.",
  videoFile: "Descargar MP4",
  closeUpdates: "Cerrar novedades",
  date15: "15 de diciembre de 2026",
  date14: "14 de diciembre de 2026",
  date13: "13 de diciembre de 2026",
  date10: "10 de diciembre de 2026",
  updateRecord: "Guarda los dos formatos y deja que el encuadre vertical siga tu cursor.",
  updateMcp: "Aprueba operadores en Flive y controla el estudio desde otro cliente.",
  updateMarkers: "Marca un momento al grabar y añade una nota para encontrarlo después.",
  updateBanners: "Crea rótulos y cintillos en movimiento con los colores de tu tema.",
  updateStudio: "Modo Estudio y overlays",
  updateStudioCopy: "Prepara escenas en Vista previa y añade overlays editables desde la galería o tus archivos.",
  updateHistory: "Ver el historial del proyecto",
};
const translations = [
  ["data-i18n", "textContent"],
  ["data-i18n-alt", "alt"],
  ["data-i18n-label", "aria-label"],
].flatMap(([selector, property]) => [...document.querySelectorAll(`[${selector}]`)].map((element) => ({
  element,
  key: element.getAttribute(selector),
  property,
  english: property === "textContent" ? element.textContent : element.getAttribute(property),
})));

const root = document.documentElement;
const englishTitle = document.title;
const languageButtons = document.querySelectorAll("[data-lang]");
const demoLinks = [...document.querySelectorAll("[data-demo-link]")];
const demoFile = document.querySelector("[data-demo-file]");
// The CDN serves the pinned MP4 files with byte-range support for seeking.
const englishDemoUrl = demoLinks[0].href;
const englishDownloadUrl = demoFile.href;
const download = document.querySelector("[data-download]");
const captions = document.querySelector("track[kind=captions]");
let currentRelease = null;

function updateDownload(lang) {
  if (!currentRelease) return;
  const { version, url } = currentRelease;
  download.href = url;
  download.textContent = lang === "es" ? `Descargar Flive ${version}` : `Download Flive ${version}`;
}

function setLanguage(lang) {
  const spanish = lang === "es";
  root.lang = lang;
  document.title = spanish ? "Flive — Un directo. Dos formatos." : englishTitle;
  for (const { element, key, property, english } of translations) {
    const translated = spanish ? ES[key] ?? english : english;
    if (property === "textContent") element.textContent = translated;
    else element.setAttribute(property, translated);
  }
  for (const button of languageButtons) {
    button.setAttribute("aria-pressed", String(button.dataset.lang === lang));
  }
  const filenameSuffix = `-${lang}.mp4`;
  for (const link of demoLinks) link.href = englishDemoUrl.replace(/-en\.mp4$/, filenameSuffix);
  demoFile.href = englishDownloadUrl.replace(/-en\.mp4$/, filenameSuffix);
  captions.srclang = lang;
  captions.label = spanish ? "Español" : "English";
  captions.src = `captions/demo-${lang}.vtt`;
  updateDownload(lang);
  document.dispatchEvent(new Event("flive:language"));
}

let savedLanguage;
try { savedLanguage = localStorage.getItem("lang"); } catch {}
const preferredLanguage = /^es\b/i.test(navigator.language) ? "es" : "en";
setLanguage(["es", "en"].includes(savedLanguage) ? savedLanguage : preferredLanguage);

for (const button of languageButtons) {
  button.addEventListener("click", () => {
    const lang = button.dataset.lang;
    try { localStorage.setItem("lang", lang); } catch {}
    setLanguage(lang);
  });
}

const dialog = document.querySelector(".video-dialog");
const video = dialog.querySelector("video");
const videoError = dialog.querySelector(".video-error");

if (typeof dialog.showModal === "function") {
  for (const link of demoLinks) {
    link.setAttribute("aria-haspopup", "dialog");
    link.addEventListener("click", (event) => {
      if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
      event.preventDefault();
      videoError.hidden = true;
      video.src = link.href;
      dialog.showModal();
      video.play().catch(() => {});
    });
  }
  video.addEventListener("error", () => {
    if (!dialog.open) return;
    if (video.src !== demoFile.href) {
      video.src = demoFile.href;
      video.play().catch(() => {});
    } else {
      videoError.hidden = false;
    }
  });
  dialog.addEventListener("close", () => {
    video.pause();
    video.removeAttribute("src");
    video.load();
  });
}

async function findRelease() {
  try {
    const response = await fetch(`https://api.github.com/repos/${REPO}/releases/latest`);
    if (!response.ok) return;
    const release = await response.json();
    const zip = release.assets?.find((asset) => /^Flive-.+-macos-arm64\.zip$/.test(asset.name));
    if (!zip) return;
    currentRelease = { version: release.tag_name.replace(/^v/, ""), url: zip.browser_download_url };
    updateDownload(root.lang);
  } catch {
    // The source-build link also works when GitHub's release API is unavailable.
  }
}

findRelease();

const updates = document.querySelector(".updates-drawer");
for (const link of document.querySelectorAll("[data-updates-link]")) {
  if (typeof updates.showModal !== "function") break;
  link.setAttribute("aria-haspopup", "dialog");
  link.addEventListener("click", (event) => {
    if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
    event.preventDefault();
    updates.showModal();
  });
}

const featureTabs = document.querySelector("[data-feature-tabs]");
const tabs = [...featureTabs.querySelectorAll("button")];
const panels = [...document.querySelectorAll("[data-feature-panel]")];

function selectFeature(tab) {
  for (const button of tabs) {
    button.setAttribute("aria-selected", String(button === tab));
    button.tabIndex = button === tab ? 0 : -1;
  }
  for (const panel of panels) panel.hidden = panel.id !== tab.dataset.panel;
}

function featureFor(hash) {
  return tabs.find((tab) => hash === `#${tab.dataset.panel}`);
}

featureTabs.setAttribute("role", "tablist");
for (const tab of tabs) {
  tab.setAttribute("role", "tab");
  tab.setAttribute("aria-controls", tab.dataset.panel);
  tab.addEventListener("click", () => selectFeature(tab));
}
for (const panel of panels) {
  panel.setAttribute("role", "tabpanel");
  panel.setAttribute("aria-labelledby", `tab-${panel.id}`);
  panel.tabIndex = 0;
}
selectFeature(featureFor(location.hash) ?? tabs[0]);
featureTabs.hidden = false;

featureTabs.addEventListener("keydown", (event) => {
  const index = tabs.indexOf(event.target);
  if (index < 0) return;
  const next = {
    ArrowLeft: (index - 1 + tabs.length) % tabs.length,
    ArrowRight: (index + 1) % tabs.length,
    Home: 0,
    End: tabs.length - 1,
  }[event.key];
  if (next === undefined) return;
  event.preventDefault();
  selectFeature(tabs[next]);
  tabs[next].focus();
});

addEventListener("hashchange", () => {
  const tab = featureFor(location.hash);
  if (!tab) return;
  selectFeature(tab);
  document.getElementById(tab.dataset.panel).scrollIntoView();
});

const menus = document.querySelectorAll(".product-menu, .mobile-menu");
document.addEventListener("click", (event) => {
  const link = event.target.closest('a[href^="#"]');
  const tab = link && featureFor(link.hash);
  if (tab && !event.defaultPrevented && !event.metaKey && !event.ctrlKey && !event.shiftKey && !event.altKey) {
    event.preventDefault();
    selectFeature(tab);
    if (location.hash !== link.hash) history.pushState(null, "", link.hash);
    const panel = document.getElementById(tab.dataset.panel);
    panel.focus({ preventScroll: true });
    panel.scrollIntoView();
  }
  for (const menu of menus) {
    if (!menu.contains(event.target) || link) menu.open = false;
  }
});

for (const menu of menus) {
  menu.addEventListener("keydown", (event) => {
    if (event.key !== "Escape" || !menu.open) return;
    menu.open = false;
    menu.querySelector("summary").focus();
  });
}
