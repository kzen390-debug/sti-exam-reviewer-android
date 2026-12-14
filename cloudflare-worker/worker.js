const REPO = "kzen390-debug/sti-exam-reviewer-android";
const CORS_HEADERS = {
  "Access-Control-Allow-Origin": "*",
  "Access-Control-Allow-Methods": "GET, OPTIONS",
  "Access-Control-Allow-Headers": "Content-Type",
};
function parseVersionCode(tag) {
  const clean = String(tag || "").replace(/^v/i, "");
  const parts = clean.split(".").map((n) => parseInt(n, 10) || 0);
  return (parts[0] || 1) * 10000 + (parts[1] || 0) * 100 + (parts[2] || 0);
}
async function fetchLatestRelease() {
  const res = await fetch(`https://api.github.com/repos/${REPO}/releases/latest`, {
    headers: { "User-Agent": "sti-reviewer-updater-worker/1.0", "Accept": "application/vnd.github+json" },
    cf: { cacheTtl: 60, cacheEverything: true },
  });
  if (!res.ok) return { error: `GitHub API returned ${res.status}`, status: res.status };
  const release = await res.json();
  const apkAsset = (release.assets || []).find((a) => a.name && a.name.toLowerCase().endsWith(".apk"));
  const tagName = release.tag_name || "v1.0.0";
  return {
    repo: REPO,
    tag: tagName,
    versionName: tagName.replace(/^v/i, ""),
    versionCode: parseVersionCode(tagName),
    releaseName: release.name || tagName,
    releaseNotes: release.body || "Bug fixes and reviewer updates.",
    publishedAt: release.published_at || null,
    apkName: apkAsset ? apkAsset.name : null,
    apkSizeBytes: apkAsset ? apkAsset.size : 0,
    apkUrl: apkAsset ? apkAsset.browser_download_url : null,
    htmlUrl: release.html_url || `https://github.com/${REPO}/releases`,
    packageId: "edu.sti.kalibo.reviewer",
  };
}
export default {
  async fetch(request) {
    if (request.method === "OPTIONS") return new Response(null, { status: 204, headers: CORS_HEADERS });
    const url = new URL(request.url);
    if (url.pathname === "/health") {
      return new Response(JSON.stringify({ ok: true, service: "sti-reviewer-updater", repo: REPO }), {
        headers: { "Content-Type": "application/json", ...CORS_HEADERS },
      });
    }
    const data = await fetchLatestRelease();
    if (data.error) {
      return new Response(JSON.stringify(data), { status: data.status === 404 ? 404 : 502, headers: { "Content-Type": "application/json", ...CORS_HEADERS } });
    }
    if (url.pathname === "/download" && data.apkUrl) return Response.redirect(data.apkUrl, 302);
    return new Response(JSON.stringify(data, null, 2), {
      headers: { "Content-Type": "application/json", "Cache-Control": "public, max-age=60", ...CORS_HEADERS },
    });
  },
};
