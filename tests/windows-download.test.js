"use strict";
// Simulated metadata only. No program is downloaded or run.
const assert = require("node:assert/strict");
const {test} = require("node:test");
const {windowsAsset, configureWindowsDownload} = require("../docs/site/windows.js");

const repo = "https://github.com/example-owner/RustyIPScanner";
const tag = "v9.8.7", hash = "ab".repeat(32);
const name = "RustyIPScanner-9.8.7-x64.exe";
const url = repo + "/releases/download/" + tag + "/" + name;
const example = {name, state: "uploaded", size: 12345, digest: "sha256:" + hash, browser_download_url: url};
function response(asset = {}, release = {}) {
  const data = {tag_name: tag, published_at: "2026-01-01T00:00:00Z", draft: false, prerelease: false,
    assets: [{...example, ...asset}], ...release};
  return async () => ({ok: true, json: async () => data});
}
function documentStub(version = tag, sha = hash) {
  const nodes = {};
  return {
    querySelector: key => ({content: key.includes("windows-sha256") ? sha : version}),
    getElementById: id => nodes[id] ??= {hidden: true, "aria-disabled": "true", removeAttribute(key) { delete this[key]; }}
  };
}

test("no review means no HTTP requests and no download target", async () => {
  const page = documentStub("", "");
  let calls = 0;
  await configureWindowsDownload(repo, page, () => { calls++; });
  assert.equal(calls, 0);
  assert.equal(page.getElementById("windows-download").href, undefined);
  assert.equal(page.getElementById("windows-download")["aria-disabled"], "true");
});

test("approved button goes directly to the Windows executable", async () => {
  const page = documentStub(tag, hash.toUpperCase());
  const requests = [];
  await configureWindowsDownload(repo, page, async (endpoint, opts) => {
    requests.push([endpoint, opts.credentials, opts.redirect]);
    return response()();
  });
  assert.deepEqual(requests, [["https://api.github.com/repos/example-owner/RustyIPScanner/releases/tags/v9.8.7",
    "omit", "error"]]);
  const button = page.getElementById("windows-download");
  assert.equal(button.href, url);
  assert.equal(button.download, name);
  assert.equal(button["aria-disabled"], undefined);
  assert.equal(page.getElementById("asset-hash").textContent, hash);
  assert.equal(page.getElementById("asset-info").hidden, false);
});

test("filename variants, companion files and GitHub owner case", async () => {
  for (const filename of ["RustyIPScanner.exe", "RustyIPScanner-x64.exe", name]) {
    const direct = url.replace("example-owner", "Example-Owner").replace(name, filename);
    const assets = [{...example, name: "source.zip"}, {...example, name: filename, browser_download_url: direct}];
    const actual = await windowsAsset(repo, tag, hash, response({}, {assets}));
    assert.equal(actual.href, direct);
  }
});

test("reported digests stay blocked regardless of release name", async () => {
  for (const sha of [
    "8d5440fb54f0843e633cf4b16309d109d9e397f61f62abea95aeb70d506ba75a",
    "0b193a1f13bf3f2249d6e9e02d3fe10aa03d9c973e826c0fcbf29457c9da60b5"
  ]) {
    const page = documentStub(tag, sha.toUpperCase());
    let calls = 0;
    await configureWindowsDownload(repo, page, async () => {
      calls++;
      return response({digest: "sha256:" + sha})();
    });
    assert.equal(calls, 0);
    assert.equal(page.getElementById("windows-download").href, undefined);
  }
});

test("missing metadata, historical releases and invalid repository paths", async () => {
  const cases = [[repo, "", hash], [repo, tag, ""], [repo, tag, "bad"],
    ["https://example.com/a/b", tag, hash], ["https://github.com/a/..", tag, hash],
    [repo, "v0.4.0", hash], [repo, "v0.5.0-rc.2", hash], [repo, "../main", hash]];
  let calls = 0;
  for (const args of cases) assert.equal(await windowsAsset(...args, async () => { calls++; }), null);
  assert.equal(calls, 0);
});

test("missing, ambiguous, draft, unpublished or wrong release", async () => {
  for (const change of [{draft: true}, {prerelease: true}, {published_at: null}, {tag_name: "v9.8.6"},
    {assets: []}, {assets: null}, {assets: [example, example]}]) {
    assert.equal(await windowsAsset(repo, tag, hash, response({}, change)), null);
  }
});

test("reject wrong digest, file type, name, size, repository, host, path and URL parameters", async () => {
  for (const change of [{digest: "sha256:" + "aa".repeat(32)}, {digest: null}, {state: "new"}, {size: 0},
    {name: "setup.exe"}, {name: name + ".zip"}, {name: "RustyIPScanner-9.8.6-x64.exe"},
    ...[url.replace("github.com", "example.org"), url.replace("https:", "http:"),
      url.replace("example-owner", "another"), url.replace(name, "unrelated.exe"),
      url.replace(tag, "v9.7.6"), url + "?extra", url + "#fragment", "not a URL"]
      .map(browser_download_url => ({browser_download_url}))]) {
    assert.equal(await windowsAsset(repo, tag, hash, response(change)), null);
  }
});

test("GitHub errors never trigger a fallback download", async () => {
  for (const request of [async () => ({ok: false}), async () => {throw Error("offline");},
    async () => ({ok: true, json: async () => {throw Error("invalid");}})]) {
    const page = documentStub();
    await configureWindowsDownload(repo, page, request);
    assert.equal(page.getElementById("windows-download").href, undefined);
    assert.equal(page.getElementById("unavailable").hidden, false);
  }
});

test("the pending RC2 page exposes the reference checksum but no download", async () => {
  const html = require("node:fs").readFileSync(require("node:path").join(__dirname, "../docs/index.html"), "utf8");
  const script = require("node:fs").readFileSync(require("node:path").join(__dirname, "../docs/site/app.js"), "utf8");
  const sha = "0b193a1f13bf3f2249d6e9e02d3fe10aa03d9c973e826c0fcbf29457c9da60b5";
  assert.ok(html.includes('id="review-hash">' + sha + '</code>'));
  assert.ok(html.includes('id="review-name">RustyIPScanner-0.5.0-rc.2-x64.exe</code>'));
  assert.match(html, /id="review-link"[^>]+href="#release-status"/);
  assert.match(html, /name="windows-release-tag" content=""/);
  assert.match(html, /name="windows-sha256" content=""/);
  assert.ok(!/href="[^"]*\.exe/i.test(html));
  assert.ok(script.includes("de526eb55c54bdc4ee2160636d435963df006a2e"));
  const doc = documentStub("v0.5.0-rc.2", sha);
  let requests = 0;
  await configureWindowsDownload(repo, doc, () => { requests++; });
  assert.equal(requests, 0);
  assert.equal(doc.getElementById("windows-download").href, undefined);
});

test("a future reviewed candidate requires a matching prerelease and versioned filename", async () => {
  const version = "9.8.7-rc.5", testTag = "v" + version;
  const filename = "RustyIPScanner-" + version + "-x64.exe";
  const direct = repo + "/releases/download/" + testTag + "/" + filename;
  const asset = {name: filename, browser_download_url: direct};
  const rc = {tag_name: testTag, prerelease: true};
  const page = documentStub(testTag, hash);
  await configureWindowsDownload(repo, page, response(asset, rc));
  const button = page.getElementById("windows-download");
  assert.equal(button.href, direct);
  assert.equal(button.hidden, false);
  assert.equal(page.getElementById("review-link").hidden, true);
  assert.equal(page.getElementById("release-live").hidden, false);
  assert.equal(page.getElementById("windows-version").textContent, testTag);
  for (const bad of [response(asset, {...rc, prerelease: false}), response(asset, {...rc, draft: true}),
    response({name:"RustyIPScanner.exe", browser_download_url: direct.replace(filename, "RustyIPScanner.exe")},rc),
    response(asset, {...rc, assets: [{...example, ...asset}, {...example, ...asset, digest: "sha256:" + "f".repeat(64)}]})]) {
    assert.equal(await windowsAsset(repo, testTag, hash, bad), null);
  }
});
