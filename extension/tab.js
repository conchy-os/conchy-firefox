"use strict";

const el = id => document.getElementById(id);
const defaults = {lang: "ru", name: "", seconds: false, wall: true, greet: true, side: "left"};
const languages = {
  ru: {
    title:"Новая вкладка", settings:"Настройки", status:["Нет связи с Conchy","Палитра Conchy"],
    labels:["Язык","Имя","Секунды","Приветствие","Обои","Положение"],
    sides:["Слева","По центру","Справа"],
    hello:["Доброй ночи","Доброе утро","Добрый день","Добрый вечер"]
  },
  en: {
    title:"New Tab", settings:"Settings", status:["Conchy offline","Conchy colors"],
    labels:["Language","Name","Seconds","Greeting","Wallpaper","Position"],
    sides:["Left","Center","Right"],
    hello:["Good night","Good morning","Good afternoon","Good evening"]
  }
};
let prefs = {...defaults};
let online = false;
let timer;

function tick() {
  clearTimeout(timer);
  if (document.hidden) return;
  const now = new Date();
  const h = now.getHours();
  const pad = n => String(n).padStart(2, "0");
  const clock = el("clock");
  clock.dateTime = now.toISOString();
  clock.textContent = pad(h) + ":" + pad(now.getMinutes());
  if (prefs.seconds) {
    const sec = document.createElement("small");
    sec.textContent = pad(now.getSeconds());
    clock.append(sec);
  }
  el("date").textContent = now.toLocaleDateString(prefs.lang,
    {weekday:"long", day:"numeric", month:"long"});
  const greeting = languages[prefs.lang].hello[h < 5 || h >= 23 ? 0 : h < 12 ? 1 : h < 18 ? 2 : 3];
  el("greeting").textContent = greeting + (prefs.name.trim() ? ", " + prefs.name.trim() : "");
  const interval = prefs.seconds ? 1000 : 60000;
  timer = setTimeout(tick, interval - Date.now() % interval + 10);
}

function render() {
  const copy = languages[prefs.lang];
  document.documentElement.lang = prefs.lang;
  document.title = copy.title;
  el("options").setAttribute("aria-label", copy.settings);
  el("status").textContent = copy.status[Number(online)];
  ["lang","name","sec","greet","wall","side"].forEach((key,i) => {
    el(key+"Label").textContent = copy.labels[i];
  });
  copy.sides.forEach((v,i) => { el("side").options[i].textContent = v; });
  for (const key of Object.keys(defaults)) {
    const field = el(key);
    field[field.type === "checkbox" ? "checked" : "value"] = prefs[key];
  }
  document.body.dataset.side = prefs.side;
  el("art").hidden = !prefs.wall;
  el("greeting").hidden = !prefs.greet;
  tick();
}

function toggle(show) {
  el("prefs").hidden = !show;
  el("options").setAttribute("aria-expanded", String(show));
  if (show) el("lang").focus();
}

el("options").onclick = () => toggle(el("prefs").hidden);
document.addEventListener("keydown", event => {
  if (event.key === "Escape" && !el("prefs").hidden) { toggle(false); el("options").focus(); }
});
document.addEventListener("pointerdown", event => {
  if (!event.target.closest("#options, #prefs")) toggle(false);
});
el("prefs").onsubmit = event => { event.preventDefault(); el("name").blur(); toggle(false); };
el("prefs").onchange = event => {
  const field = event.target;
  browser.storage.local.set({[field.id]: field.type === "checkbox" ? field.checked : field.value});
};
browser.storage.onChanged.addListener((changes, area) => {
  if (area !== "local") return;
  for (const key of Object.keys(defaults)) {
    if (changes[key]) prefs[key] = changes[key].newValue ?? defaults[key];
  }
  render();
});
document.addEventListener("visibilitychange", tick);
browser.storage.local.get(defaults).then(saved => { prefs = saved; render(); });

const port = browser.runtime.connect({name:"newtab"});
port.onMessage.addListener(patch => {
  if (patch.colors) {
    const root = document.documentElement;
    for (const [k,v] of Object.entries(patch.colors)) root.style.setProperty("--" + k, v);
    root.style.colorScheme = parseInt(patch.colors.bg.slice(3,5),16) < 128 ? "dark" : "light";
  }
  if ("wallpaper" in patch) {
    el("art").style.backgroundImage = patch.wallpaper ? 'url("' + patch.wallpaper + '")' : "none";
  }
  online = patch.connected;
  el("status").textContent = languages[prefs.lang].status[Number(online)];
});
