import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { createMusic } from "./music.js";

const $ = (s) => document.querySelector(s);
const form = $("form");
const SWATCHES = {
  tint: [["#0a4bd6", "Biru"], ["#0fa3a3", "Toska"], ["#2f9e44", "Hijau"], ["#e8590c", "Jingga"], ["#d6336c", "Merah muda"], ["#7048e8", "Ungu"], ["#10131a", "Gelap"]],
  ink: [["#ffffff", "Putih"], ["#10131a", "Hitam"], ["#bfe3ff", "Biru muda"], ["#ffe8a3", "Kuning muda"], ["#ffc9de", "Merah muda"]],
};

let { os, settings, track } = await invoke("boot");
document.body.className = os;
const renderMusic = createMusic($("#spotify"));

for (const box of document.querySelectorAll(".swatches")) {
  const key = box.dataset.for;
  box.innerHTML =
    SWATCHES[key].map(([c, name]) => `<label style="--c:${c}" title="${name}"><input type="radio" name="${key}" value="${c}" aria-label="${name}" /></label>`).join("") +
    `<label class="custom" title="Pilih warna sendiri"><input type="color" data-key="${key}" aria-label="Pilih warna sendiri" /></label>`;
}

function render() {
  for (const el of form.elements) {
    if (!(el.name in settings)) continue;
    const v = settings[el.name];
    if (el.type === "checkbox") el.checked = v;
    else if (el.type === "radio") el.checked = el.value === v;
    else if (el !== document.activeElement || el.type !== "number") el.value = v;
  }
  for (const c of form.querySelectorAll("input[type=color]")) {
    const v = settings[c.dataset.key];
    c.value = v;
    const labels = [...c.closest(".swatches").children];
    const preset = labels.find((l) => l.firstElementChild.value === v && !l.classList.contains("custom"));
    labels.forEach((l) => l.classList.toggle("on", l === (preset ?? c.parentElement)));
  }
  $("#hour12").style.display = settings.mode === "clock" ? "" : "none";
  renderSpotify();
}

function renderSpotify() {
  const on = settings.spotify;
  renderMusic(on ? track : null);
  const missing = on && track?.status === "missing";
  $("#player").hidden = !on || missing;
  $("#missing").hidden = !missing;
  for (const el of document.querySelectorAll(".needs")) el.hidden = !on || missing;
  const note = $("#song small");
  if (!on) note.textContent = "Tidak ditampilkan di widget";
  else if (!track) note.textContent = os === "macos" ? "Jika macOS meminta izin, pilih Izinkan" : "Mencari aplikasi Spotify…";
  $("#denied").hidden = !(on && track?.status === "denied");
  const b = $("#connect");
  b.textContent = on ? "Putuskan" : "Hubungkan";
  b.classList.toggle("off", on);
}

async function openSpotify(target, query = "") {
  try {
    await invoke("open_spotify", { target, query });
    showError(null);
  } catch (e) {
    showError(e);
  }
}

function showError(e) {
  const err = $("#error");
  err.hidden = !e;
  err.textContent = e ? String(e) : "";
}

async function save(patch) {
  settings = { ...settings, ...patch };
  render();
  try {
    await invoke("save_settings", { settings });
    showError(null);
  } catch (e) {
    showError(e);
  }
}

form.addEventListener("submit", (e) => e.preventDefault());
form.addEventListener("input", (e) => {
  const el = e.target;
  if (el.dataset.key) return save({ [el.dataset.key]: el.value });
  if (!el.name) return;
  if (el.type === "checkbox") return save({ [el.name]: el.checked });
  if (el.type === "number" || el.type === "range") {
    if (el.checkValidity()) save({ [el.name]: Math.round(el.valueAsNumber) });
    return;
  }
  save({ [el.name]: el.value });
});
$("#connect").addEventListener("click", () => {
  track = null; // status lama tidak berlaku lagi
  save({ spotify: !settings.spotify });
});

for (const b of document.querySelectorAll("[data-open]")) {
  b.addEventListener("click", () => openSpotify(b.dataset.open));
}
const find = $("#find input");
const search = () => find.value.trim() && openSpotify("search", find.value);
$("#find button").addEventListener("click", search);
find.addEventListener("keydown", (e) => e.key === "Enter" && search());

listen("track", (e) => { track = e.payload; renderSpotify(); });
listen("settings", (e) => { settings = e.payload; render(); });
render();
