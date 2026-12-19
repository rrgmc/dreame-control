// Points the download links at the files of the newest release, and the main button at the one for
// the visitor's system. Without this script, or when GitHub does not answer, the links open the
// newest release's page.
const agent = navigator.userAgent;
const os = /Android/.test(agent) ? "android"
  : /iPhone|iPad/.test(agent) || navigator.maxTouchPoints > 1 && /Macintosh/.test(agent) ? null
  : /Windows/.test(agent) ? "windows"
  : /Macintosh/.test(agent) ? "macos"
  : /Linux/.test(agent) ? "linux"
  : null;

const mine = os && document.querySelector(`[data-os="${os}"]`);
const main = document.getElementById("main-download");
if (mine) {
  mine.classList.add("mine");
  main.textContent = `Download for ${mine.querySelector("h3").textContent}`;
}

async function newestRelease() {
  const response = await fetch("https://api.github.com/repos/rrgmc/dreame-control/releases/latest");
  if (!response.ok) return;
  const release = await response.json();
  for (const link of document.querySelectorAll("[data-asset]")) {
    const asset = release.assets.find(({ name }) => name.endsWith(link.dataset.asset));
    if (asset) link.href = asset.browser_download_url;
  }
  document.getElementById("version").textContent =
    `Version ${release.tag_name.replace(/^v/, "")}. Free, under the MIT licence.`;
}
newestRelease().catch(() => {});
