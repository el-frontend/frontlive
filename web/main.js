const REPO = "el-frontend/frontlive";

const ES = {
  skip: "Saltar al contenido",
  nav: "Secciones",
  navDemo: "Demo",
  navNew: "Novedades",
  navFeatures: "Funciones",
  navPerformance: "Rendimiento",
  language: "Idioma",
  getFlive: "Obtener Flive",
  getMac: "Obtén Flive para Mac",
  byline: "Creado por",
  heroLineOne: "Tu directo.",
  heroLineTwo: "En cada pantalla.",
  heroLead: "Tu estudio nativo para macOS. Emite en varias plataformas y graba en horizontal y vertical al mismo tiempo.",
  requirements: "macOS 14+ con Apple Silicon · Gratis y de código abierto",
  watchDemo: "Ver la demo",
  demoTitle: "Flive en acción",
  demoMeta: "Demo del producto · Español · 1:56",
  horizontalAlt: "Vista previa horizontal de un directo",
  verticalAlt: "Vista previa vertical del mismo directo",
  platformsTitle: "Emite donde está tu audiencia",
  newTitle: "Novedades de Flive",
  newLead: "Prepara la siguiente escena, guarda una copia vertical y marca los momentos que quieras encontrar después.",
  studioAlt: "Editor de escenas de Flive con los lienzos horizontal y vertical",
  studioTitle: "Modo Estudio",
  studioCopy: "Prepara escenas, fuentes y overlays en Vista previa. Aplica tus cambios a Programa cuando estén listos para salir al aire.",
  studioLink: "Guía del modo Estudio",
  cursorTitle: "Seguimiento del cursor en vertical",
  cursorCopy: "El encuadre vertical sigue el cursor con un movimiento suave y el horizontal se mantiene fijo. Ajusta el zoom, el retardo, la zona muerta y el suavizado.",
  cursorLink: "Configurar el seguimiento",
  recordTitle: "Dos MP4 en una toma",
  recordCopy: "Guarda un MP4 horizontal y otro vertical al mismo tiempo, con la misma mezcla de audio. Puedes grabar ambos sin conexión.",
  recordLink: "Configurar la grabación doble",
  overlayTitle: "Galería de overlays animados",
  overlayCopy: "Empieza con los diseños de ElFrontend, una cuenta regresiva o el chat con alertas. Importa PNG, HTML o widgets web y edita sus capas en la escena.",
  bannerTitle: "Títulos, banners y cintillos",
  bannerCopy: "Añade rótulos inferiores animados, banners centrados y texto en movimiento. Adoptan el tema de Flive y se pueden colocar por separado en cada lienzo.",
  markersTitle: "Marcadores y notas de grabación",
  markersCopy: "Pulsa ⇧⌘M para marcar un momento. Añade notas mientras grabas o abre una grabación anterior para consultar sus marcas de tiempo.",
  mcpTitle: "Control remoto por MCP",
  mcpCopy: "Controla la grabación, las escenas, los banners, el audio y el chat con un cliente MCP autorizado. Aprueba y revoca el acceso en Flive.",
  mcpLink: "Guía de configuración de MCP",
  featuresTitle: "Todo lo que necesitas para salir en directo",
  guideLink: "Leer la guía de Flive",
  streamTitle: "Multistream y dos formatos",
  streamCopy: "Envía cada formato a varios destinos y cámbialos en pleno directo. Configura cada lienzo por separado, con salidas horizontal y vertical independientes para YouTube.",
  connectTitle: "Twitch y YouTube integrados",
  connectCopy: "Conecta tus cuentas para configurar las claves de emisión y reunir ambos chats en un panel. Gestiona los datos de Twitch, haz pruebas y usa Enhanced Broadcasting con Dual Format.",
  chatTitle: "Chat y alertas en pantalla",
  chatCopy: "Muestra el chat o destaca un mensaje con su avatar y emojis. Añade a la escena alertas de suscripciones y regalos de Twitch.",
  sourceTitle: "Capturas, escenas y efectos",
  sourceCopy: "Combina pantallas, ventanas, cámaras, micrófonos, audio del sistema, imágenes, videos, texto y páginas web. Añade transiciones y elimina el fondo de tu cámara con el Neural Engine.",
  reliableTitle: "Pensado para directos largos",
  reliableCopy: "La tasa de bits adaptable, la reconexión de destinos y la recuperación de capturas te mantienen en directo. Oculta las notificaciones de macOS y conserva los segmentos guardados si se interrumpe la grabación.",
  obsTitle: "Trae tu configuración de OBS",
  obsCopy: "Importa tu perfil activo de OBS y su colección de escenas, con las fuentes compatibles y los destinos de Aitum Multistream. Usa Flive en español o inglés.",
  perfTitle: "Ligero en tu Mac",
  perfCopy: "Flive está escrito en Rust para Apple Silicon. Metal compone tus escenas y VideoToolbox codifica en el Media Engine de tu Mac.",
  perfLink: "Cómo reduce Flive el uso de recursos",
  buffersTitle: "Búferes de video compartidos",
  buffersCopy: "La captura, la composición, la vista previa y la codificación comparten los mismos búferes de GPU.",
  framesTitle: "Menos trabajo al dibujar",
  framesCopy: "Flive omite las escenas que se mantienen iguales y pausa la vista previa al ocultar la ventana.",
  encodeTitle: "Codificación compartida",
  encodeCopy: "Los destinos compatibles reciben el mismo video codificado para cada formato.",
  build: "Compilar desde el código",
  releases: "Ver versiones",
  footerNav: "Enlaces del proyecto",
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
  document.title = spanish ? "Flive — Tu directo. En cada pantalla." : englishTitle;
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
