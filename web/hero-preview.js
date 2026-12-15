(() => {
  const preview = document.querySelector("[data-hero-preview]");
  if (!preview) return;

  const video = preview.querySelector("video");
  const toggle = preview.querySelector("[data-preview-toggle]");
  const playLabel = preview.querySelector("[data-preview-play]");
  const pauseLabel = preview.querySelector("[data-preview-pause]");
  const beats = [...preview.querySelectorAll("[data-preview-beat]")];
  const motion = matchMedia("(prefers-reduced-motion: reduce)");
  let visible = false;
  let userPreference = null;
  let failed = false;

  function updateControls() {
    playLabel.hidden = !video.paused;
    pauseLabel.hidden = video.paused;
  }

  function updateBeat() {
    const active = beats.findLast((beat) => video.currentTime >= Number(beat.dataset.previewBeat));
    for (const beat of beats) beat.hidden = beat !== active;
  }

  function play() {
    if (failed) return;
    if (!video.hasAttribute("src")) video.src = video.dataset.src;
    video.play().catch(updateControls);
  }

  function updatePlayback() {
    if (visible && !document.hidden && (userPreference ?? !motion.matches)) {
      if (video.paused) play();
    } else {
      video.pause();
    }
  }

  toggle.addEventListener("click", () => {
    userPreference = video.paused;
    if (userPreference) play();
    else video.pause();
  });

  video.addEventListener("play", updateControls);
  video.addEventListener("pause", updateControls);
  video.addEventListener("timeupdate", updateBeat);
  video.addEventListener("error", () => {
    failed = true;
    toggle.hidden = true;
    video.removeAttribute("src");
    video.load();
    updateBeat();
  });

  if ("IntersectionObserver" in window) {
    new IntersectionObserver(([entry]) => {
      visible = entry.intersectionRatio >= 0.25;
      updatePlayback();
    }, { threshold: 0.25 }).observe(video);
  } else {
    visible = true;
  }

  motion.addEventListener("change", updatePlayback);
  document.addEventListener("visibilitychange", updatePlayback);
  toggle.hidden = false;
  updatePlayback();
})();
