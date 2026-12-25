import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { PAUSE, PLAY } from "./icons.js";
import { createMusic } from "./music.js";
import { createRipple } from "./ripple.js";

const $ = (s) => document.querySelector(s);
const body = document.body;
const root = document.documentElement.style;
const reduced = matchMedia("(prefers-reduced-motion: reduce)");

const PHASE = { focus: "Fokus", shortBreak: "Istirahat", longBreak: "Istirahat panjang" };

let { os, settings, timer, track } = await invoke("boot");
const renderMusic = createMusic($("#music"));
const drop = createRipple($("#ripple"));

function ripple(x, y, power) {
  if (settings.water && !reduced.matches) drop(x, y, power);
}
const rippleCenter = () => ripple(innerWidth / 2, innerHeight / 2, 1.3);

// ---------- waktu ----------

function setTime(text) {
  const el = $("#time");
  el.classList.toggle("long", text.length > 5);
  while (el.children.length > text.length) el.lastChild.remove();
  [...text].forEach((ch, i) => {
    let slot = el.children[i];
    if (!slot) {
      slot = document.createElement("span");
      slot.className = "d";
      el.append(slot);
    }
    const cur = slot.querySelector("span:not(.old)");
    if (cur?.textContent === ch) return;
    slot.querySelector(".old")?.remove();
    const next = document.createElement("span");
    next.textContent = ch;
    if (cur) {
      next.className = "in";
      cur.className = "old";
      cur.addEventListener("animationend", () => cur.remove(), { once: true });
      if (!settings.water || reduced.matches) cur.remove();
    }
    slot.append(next);
  });
  el.setAttribute("aria-label", text);
}

const two = (n) => String(n).padStart(2, "0");

function clockText(d) {
  const h = settings.hour12 ? d.getHours() % 12 || 12 : two(d.getHours());
  return `${h}:${two(d.getMinutes())}${settings.showSeconds ? `:${two(d.getSeconds())}` : ""}`;
}

let clockTimer;
function runClock() {
  clearTimeout(clockTimer);
  if (settings.mode !== "clock") return;
  const now = new Date();
  setTime(clockText(now));
  $("#phase").textContent = now.toLocaleDateString("id-ID", { weekday: "long", day: "numeric", month: "long" });
  clockTimer = setTimeout(runClock, 1000 - now.getMilliseconds() + 5);
}

// Animasi CSS memaksa WebKit menggambar 60 fps terus-menerus (sekitar 16% CPU).
// Gerak ombak sangat lambat, jadi 12 langkah per detik sudah cukup halus.
const waves = document.querySelectorAll("#level svg");
let waveTimer = 0;
let flow = 0;
function runWaves(on) {
  if (on === !!waveTimer) return;
  clearInterval(waveTimer);
  waveTimer = on ? setInterval(() => {
    const w = innerWidth;
    flow += 1;
    waves[0].style.transform = `translate3d(${-(flow % w)}px, 0, 0)`;
    waves[1].style.transform = `translate3d(${((flow * 0.6) % w) - w}px, 0, 0)`;
  }, 80) : 0;
}

let level = 0;
function setLevel(next) {
  body.classList.toggle("surge", Math.abs(next - level) > 0.01);
  level = next;
  root.setProperty("--level", next);
}

function renderTimer() {
  const { leftSec, totalSec, running, phase, done, longEvery } = timer;
  setLevel(settings.mode === "timer" ? 1 - leftSec / totalSec : 0);
  runWaves(running && settings.mode === "timer" && settings.water && !reduced.matches);
  const main = $("button.main");
  main.firstElementChild.innerHTML = running ? PAUSE : PLAY;
  main.setAttribute("aria-label", running ? "Jeda" : "Mulai");
  if (settings.mode !== "timer") return;

  // Tanpa detik, menit dibulatkan ke atas supaya tidak pernah tampil 0 saat masih berjalan.
  setTime(settings.showSeconds ? `${two(Math.floor(leftSec / 60))}:${two(leftSec % 60)}` : `${Math.ceil(leftSec / 60)}m`);
  $("#phase").textContent = PHASE[phase];
  $("#dots").innerHTML = Array.from({ length: longEvery }, (_, i) => `<i class="${i < done ? "on" : ""}"></i>`).join("");
}

// ---------- tampilan ----------

function renderSettings() {
  const s = settings;
  const rgb = s.tint.match(/\w\w/g).map((h) => parseInt(h, 16)).join(" ");
  body.className = [os, s.size, s.mode, `font-${s.font}`, s.water ? "" : "dry"].filter(Boolean).join(" ");
  root.setProperty("--ink", s.ink);
  root.setProperty("--tint", rgb);
  root.setProperty("--strength", s.tintStrength / 100);
  // Windows 11 membulatkan jendela sendiri dengan radius 8px.
  root.setProperty("--radius", os === "windows" ? "8px" : s.size === "medium" ? "30px" : "36px");
  $("#time").style.fontWeight = s.weight;
  $("#music").hidden = !s.spotify;
  runClock();
  renderTimer();
}

// ---------- interaksi ----------

for (const b of document.querySelectorAll("[data-timer]")) {
  b.addEventListener("click", () => invoke("timer_action", { action: b.dataset.timer }));
}
addEventListener("contextmenu", (e) => {
  e.preventDefault();
  invoke("show_menu");
});
addEventListener("pointerdown", (e) => e.button === 0 && ripple(e.clientX, e.clientY, 1));
addEventListener("pointermove", (e) => {
  body.classList.add("hover");
  root.setProperty("--mx", `${e.clientX}px`);
  root.setProperty("--my", `${e.clientY}px`);
});
document.documentElement.addEventListener("pointerleave", () => body.classList.remove("hover"));

// Dua gelombang mulus: periodenya 600 = setengah viewBox, jadi pergeseran -50% tidak terlihat sambungannya.
document.querySelectorAll("#water path").forEach((path, i) => {
  const amp = i ? 1.6 : 2.2;
  let d = `M0 ${amp}`;
  for (let x = 0; x < 1200; x += 600) d += ` q150 ${-amp * 2} 300 0 t300 0`;
  path.setAttribute("d", `${d} V80 H0 Z`);
});

await Promise.all([
  listen("timer", (e) => { timer = e.payload; renderTimer(); }),
  listen("finished", rippleCenter),
  listen("track", (e) => { renderMusic(e.payload); }),
  listen("settings", (e) => {
    const resized = e.payload.size !== settings.size || e.payload.spotify !== settings.spotify;
    settings = e.payload;
    renderSettings();
    if (resized) rippleCenter();
  }),
]);
renderSettings();
renderMusic(track);
