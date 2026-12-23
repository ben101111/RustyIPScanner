"use strict";

// The hold list is independent of the approval fields. Renaming a file does not clear a report.
const heldWindowsDigests = new Set([
  "8d5440fb54f0843e633cf4b16309d109d9e397f61f62abea95aeb70d506ba75a",
  "0b193a1f13bf3f2249d6e9e02d3fe10aa03d9c973e826c0fcbf29457c9da60b5"
]);

async function windowsAsset(base, tag, digest, request) {
  const repository = /^https:\/\/github\.com\/([a-z0-9-]+\/[\w.-]+)$/i.exec(base)?.[1];
  if (!repository || /\/\.{1,2}$/.test(repository)) return null;
  if (!/^v?\d+\.\d+\.\d+(?:-rc\.[1-9]\d*)?$/.test(tag) ||
      /^v?(?:0\.4\.0|0\.5\.0-rc\.2)$/.test(tag)) return null;
  const candidate = tag.includes("-rc.");
  if (!/^[a-f0-9]{64}$/.test(digest) || heldWindowsDigests.has(digest)) return null;

  // Fetch only public metadata. The browser requests the program only on a deliberate click.
  const controller = new AbortController();
  const timeout = setTimeout(() => controller.abort(), 8000);
  try {
    const result = await request("https://api.github.com/repos/" + repository + "/releases/tags/" + tag, {
      signal: controller.signal, credentials: "omit", redirect: "error", cache: "no-store",
      referrerPolicy: "no-referrer", headers: {Accept: "application/vnd.github+json"}
    });
    if (!result.ok) return null;
    const release = await result.json();
    if (release.draft !== false || release.prerelease !== candidate || release.tag_name !== tag ||
        !release.published_at || !Array.isArray(release.assets)) return null;

    const version = tag.replace(/^v/, "");
    const names = new Set(["rustyipscanner-" + version + "-x64.exe"]);
    if (!candidate) {
      names.add("rustyipscanner.exe");
      names.add("rustyipscanner-x64.exe");
    }
    const matches = release.assets.filter(file =>
      typeof file?.name === "string" && names.has(file.name.toLowerCase()) &&
      file.state === "uploaded" && Number.isSafeInteger(file.size) && file.size > 0 &&
      file.digest?.toLowerCase() === "sha256:" + digest
    );
    if (matches.length !== 1 || release.assets.filter(file =>
      file?.name?.toLowerCase() === matches[0].name.toLowerCase()).length !== 1) return null;
    const asset = matches[0];
    const url = new URL(asset.browser_download_url);
    const suffix = "/releases/download/" + tag + "/" + asset.name;
    // GitHub owner names can differ in case from the github.io hostname.
    if (url.origin !== "https://github.com" || url.username || url.password || url.search || url.hash ||
        !url.pathname.endsWith(suffix) ||
        url.pathname.slice(0, -suffix.length).toLowerCase() !== "/" + repository.toLowerCase()) return null;
    return {href: url.href, name: asset.name, version, digest};
  } catch {
    return null;
  } finally {
    clearTimeout(timeout);
  }
}

async function configureWindowsDownload(base, page = document, request = fetch) {
  const byId = id => page.getElementById(id);
  const meta = name => page.querySelector('meta[name="' + name + '"]')?.content.trim() || "";
  const tag = meta("windows-release-tag");
  const digest = meta("windows-sha256").toLowerCase();
  if (!tag && !digest) return;
  byId("on-hold").hidden = true;
  byId("checking").hidden = false;
  const asset = await windowsAsset(base, tag, digest, request);
  byId("checking").hidden = true;
  if (!asset) {
    byId("unavailable").hidden = false;
    return;
  }

  byId("windows-version").textContent = "v" + asset.version;
  byId("asset-name").textContent = asset.name;
  byId("asset-hash").textContent = asset.digest;
  byId("availability").hidden = true;
  byId("asset-info").hidden = false;
  const button = byId("windows-download");
  byId("review-link").hidden = true;
  byId("review-summary").hidden = true;
  byId("release-description").hidden = true;
  byId("release-live").hidden = false;
  button.hidden = false;
  button.href = asset.href;
  button.download = asset.name;
  button.removeAttribute("aria-disabled");
}

if (typeof module !== "undefined") module.exports = {windowsAsset, configureWindowsDownload};
