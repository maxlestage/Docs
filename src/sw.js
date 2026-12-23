// Docs hors ligne : l'accueil de chaque langue dès la première visite, puis chaque page
// lue. Ce modèle est complété par src/pwa.rs (la version, le chemin et les listes).
// Tous les sites de l'auteur partagent la même origine : ce script ne touche qu'aux
// caches qui commencent par son préfixe.
const PREFIX = "docs-apprendre-programmer-";
const FILES = PREFIX + __VERSION__; // l'accueil, les styles, le script : neufs à chaque version
const PAGES = PREFIX + "pages"; // les pages lues : gardées d'une version à l'autre
const MAX_PAGES = 150;
const BASE = __BASE__;
const PRECACHE = __PRECACHE__;
const OFFLINE = __OFFLINE__;

self.addEventListener("install", (event) => {
  // « reload » : une vieille copie du navigateur ne doit pas entrer dans le nouveau cache.
  event.waitUntil(
    caches.open(FILES)
      .then((cache) => cache.addAll(PRECACHE.map((url) => new Request(url, { cache: "reload" }))))
      .then(() => self.skipWaiting()),
  );
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    caches.keys()
      .then((keys) => Promise.all(
        keys.filter((key) => key.startsWith(PREFIX) && key !== FILES && key !== PAGES).map((key) => caches.delete(key)),
      ))
      .then(() => self.clients.claim())
      .then(keepOpenPages),
  );
});

// La première page lue l'a été avant ce script : elle est gardée elle aussi.
async function keepOpenPages() {
  const windows = await self.clients.matchAll({ type: "window" });
  await Promise.all(windows.map(async (client) => {
    const { pathname } = new URL(client.url);
    if (!pathname.startsWith(BASE) || PRECACHE.includes(pathname)) return;
    const response = await fetch(pathname).catch(() => null);
    if (response && response.ok) await keepPage(pathname, response);
  })).catch(() => {});
}

// La page hors ligne, dans la langue de l'adresse demandée.
function offlinePage(path) {
  const lang = ["en", "es"].find((code) => path.startsWith(BASE + code + "/"));
  return OFFLINE[lang || "fr"];
}

// Garde une page lue ; au-delà de MAX_PAGES, les plus anciennes partent.
async function keepPage(path, response) {
  if (PRECACHE.includes(path)) return (await caches.open(FILES)).put(path, response);
  const cache = await caches.open(PAGES);
  await cache.delete(path);
  await cache.put(path, response);
  const keys = await cache.keys();
  await Promise.all(keys.slice(0, Math.max(0, keys.length - MAX_PAGES)).map((key) => cache.delete(key)));
}

// Les pages : le réseau d'abord (toujours la dernière version), sinon la copie, sinon
// la page hors ligne.
async function page(event, path) {
  try {
    const response = await fetch(event.request);
    if (response.ok) event.waitUntil(keepPage(path, response.clone()).catch(() => {}));
    return response;
  } catch (error) {
    const options = { ignoreSearch: true, ignoreVary: true };
    const files = await caches.open(FILES);
    const pages = await caches.open(PAGES);
    return (await files.match(path, options))
      || (await pages.match(path, options))
      || (await files.match(offlinePage(path), options))
      || Response.error();
  }
}

// Les fichiers : la copie tout de suite, rafraîchie derrière.
async function file(event) {
  const cache = await caches.open(FILES);
  const copy = await cache.match(event.request, { ignoreVary: true });
  const network = fetch(event.request).then((response) => {
    if (response.ok && response.type === "basic") {
      event.waitUntil(cache.put(event.request, response.clone()).catch(() => {}));
    }
    return response;
  });
  if (copy) {
    event.waitUntil(network.catch(() => {}));
    return copy;
  }
  // Une page gardée avant une mise à jour demande `site.css?v=…` d'avant : le nouveau.
  return network.catch(async (error) => {
    const other = await cache.match(event.request, { ignoreSearch: true, ignoreVary: true });
    if (other) return other;
    throw error;
  });
}

self.addEventListener("fetch", (event) => {
  const { request } = event;
  const url = new URL(request.url);
  if (request.method !== "GET" || url.origin !== self.location.origin || !url.pathname.startsWith(BASE)) return;
  event.respondWith(request.mode === "navigate" ? page(event, url.pathname) : file(event));
});
