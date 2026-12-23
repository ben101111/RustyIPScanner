"use strict";

function projectURL(host, path, configured) {
  // Use only GitHub owners and repository names, never a URL from a query parameter.
  const owner = host.match(/^([a-z0-9-]+)\.github\.io$/i)?.[1];
  const repo = path.split("/")[1];
  const candidate = configured || (owner ? owner + "/" + (repo && repo !== "index.html" ? repo : host) : "");
  return /^[\w-]+\/[\w.-]+$/.test(candidate) && !candidate.endsWith("/..") && !candidate.endsWith("/.")
    ? "https://github.com/" + candidate
    : "";
}

const root = document.documentElement;
const base = projectURL(location.hostname, location.pathname, document.querySelector('meta[name="github-repository"]').content.trim());
// This commit predates the download package. Never fall back to a moving branch or release.
const sourceCommit = "de526eb55c54bdc4ee2160636d435963df006a2e";
const one = (selector) => document.querySelector(selector);
const all = (selector) => [...document.querySelectorAll(selector)];
if (base) {
  const archive = one("#source-archive");
  archive.href = base + "/archive/" + sourceCommit + ".zip";
  archive.hidden = false;
}
for (const link of all('a[href="#release-status"]')) {
  link.addEventListener("click", () => { one("#release-status").open = true; });
}
// This button only copies the displayed text. It never reads a disk file or the clipboard.
let copyTimeout;
function showCopyState(id) {
  for (const label of all("#copy-hash span")) label.hidden = label.id !== id;
}
one("#copy-hash").addEventListener("click", async () => {
  clearTimeout(copyTimeout);
  const digest = one("#review-hash");
  try {
    await navigator.clipboard.writeText(digest.textContent);
    showCopyState("copied-label");
  } catch {
    const range = document.createRange();
    range.selectNodeContents(digest);
    const selection = window.getSelection();
    selection.removeAllRanges();
    selection.addRange(range);
    showCopyState("select-label");
  }
  copyTimeout = setTimeout(() => showCopyState("copy-label"), 3000);
});
const image = one("#shot");
const dialog = one("dialog");
let view = "devices";

const translations = all("[data-de]").map(element => [element, element.textContent]);
const labels = all("[data-aria-de]").map(element => [element, element.getAttribute("aria-label")]);

function updateLinks(de) {
  const local = de
    ? {repo: "de/README.md", guide: "de/usage.md", security: "de/security.md", log: "de/changelog.md", build: "de/development.md"}
    : {repo: "../README.md", guide: "usage.md", security: "../SECURITY.md", log: "../CHANGELOG.md", build: "development.md"};
  // A local HTTP server may expose only docs/. Opening index.html directly
  // from a checkout also gives access to the repository root.
  const standaloneServer = !base && location.protocol !== "file:";
  if (standaloneServer) {
    local.repo = "#features";
  }
  for (const link of all("[data-link]")) {
    if (standaloneServer && (link.dataset.link === "log" || link.dataset.link === "security")) {
      link.hidden = true;
      continue;
    }
    const key = link.dataset.link;
    const path = local[key].startsWith("../") ? local[key].slice(3) : "docs/" + local[key];
    link.href = base ? (key === "repo" ? base : base + "/blob/main/" + path) : local[key];
  }
  if (base) one("#source-label").textContent = de ? "Auf GitHub ansehen" : "View on GitHub";
  else if (!standaloneServer) one("#source-label").textContent = de ? "Projektübersicht" : "Project overview";
}

function showPreview(next) {
  view = next;
  const de = root.lang === "de";
  const ports = view === "ports";
  const file = (de ? "de/" : "") + (ports ? "ports.png" : "preview.png");
  const caption = ports
    ? (de ? "Beispiel für eine Portübersicht" : "Example port overview")
    : (de ? "Beispielhafte Geräteliste mit Netzkarte und ausgewähltem NAS" : "Example device list with a network map and the selected NAS");
  image.src = file;
  image.alt = caption;
  one(".showcase").dataset.current = view;
  one(".screen").href = file;
  one("#full").href = file;
  for (const button of all("[data-view]")) {
    button.setAttribute("aria-pressed", String(button.dataset.view === view));
  }
}

function setLanguage(lang) {
  const de = lang === "de";
  root.lang = lang;
  document.title = de ? "RustyIPScanner — Lokale Netzwerkübersicht für Windows" : "RustyIPScanner — Local network inventory for Windows";
  for (const [element, english] of translations) element.textContent = de ? element.dataset.de : english;
  for (const [element, english] of labels) element.setAttribute("aria-label", de ? element.dataset.ariaDe : english);
  for (const button of all("[data-lang]")) button.setAttribute("aria-pressed", String(button.dataset.lang === lang));
  updateLinks(de);
  showPreview(view);
}

function enlarge(event) {
  if (typeof dialog.showModal !== "function") return;
  event.preventDefault();
  one("#large").src = image.src;
  one("#large").alt = image.alt;
  dialog.showModal();
}

for (const button of all("[data-lang]")) {
  button.addEventListener("click", () => {
    setLanguage(button.dataset.lang);
    if (location.protocol === "file:") return;
    const url = new URL(location.href);
    if (root.lang === "de") url.searchParams.set("lang", "de");
    else url.searchParams.delete("lang");
    history.replaceState(null, "", url);
  });
}
for (const button of all("[data-view]")) button.addEventListener("click", () => showPreview(button.dataset.view));
one(".screen").addEventListener("click", enlarge);
one(".expand").addEventListener("click", enlarge);
one("dialog button").addEventListener("click", () => dialog.close());
dialog.addEventListener("click", event => {
  if (event.target === dialog) dialog.close();
});
setLanguage(new URLSearchParams(location.search).get("lang") === "de" ? "de" : "en");
root.classList.add("ready");
if (typeof configureWindowsDownload === "function") configureWindowsDownload(base);
