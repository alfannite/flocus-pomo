import { invoke } from "@tauri-apps/api/core";
import { DOWNLOAD, PAUSE, PLAY } from "./icons.js";

const NOTE = {
  closed: "Belum ada lagu yang diputar",
  missing: "Tidak ada di komputer ini",
  denied: "Izin belum diberikan",
};
const CLOSED = { status: "closed", title: "", artist: "", art: "" };

/** Sampul, judul, dan tombol pemutar; dipakai widget dan Pengaturan. */
export function createMusic(root) {
  const $ = (s) => root.querySelector(s);
  const toggle = $('[data-player="toggle"]');
  let track = CLOSED;

  function render(next) {
    track = next ?? CLOSED;
    const { status, title, artist, art } = track;
    const active = status === "playing" || status === "paused";
    const playing = status === "playing";
    $("#song b").textContent = active ? title : "Spotify";
    $("#song small").textContent = active ? artist : NOTE[status];
    const img = $("#art img");
    img.hidden = !(active && art);
    $("#art svg").style.display = img.hidden ? "" : "none";
    if (art && img.src !== art) img.src = art;
    const missing = status === "missing";
    toggle.firstElementChild.innerHTML = missing ? DOWNLOAD : playing ? PAUSE : PLAY;
    toggle.setAttribute("aria-label", missing ? "Unduh Spotify" : playing ? "Jeda lagu" : active ? "Putar lagu" : "Buka Spotify");
    for (const b of root.querySelectorAll("[data-player]")) if (b !== toggle) b.hidden = !active;
  }

  for (const b of root.querySelectorAll("[data-player]")) {
    b.addEventListener("click", () => {
      if (b !== toggle) return invoke("spotify", { command: b.dataset.player });
      if (track.status !== "playing" && track.status !== "paused") {
        return invoke("open_spotify", { target: track.status === "missing" ? "download" : "home", query: "" });
      }
      // Kirim maksudnya (putar atau jeda), bukan "balikkan", dan tampilkan seketika.
      // Keadaan sebenarnya dari Spotify menyusul dan selalu menang.
      const play = track.status === "paused";
      render({ ...track, status: play ? "playing" : "paused" });
      invoke("spotify", { command: play ? "play" : "pause" });
    });
  }
  return render;
}
