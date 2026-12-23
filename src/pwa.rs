//! L'application installable : un manifeste par langue et le service worker (`sw.js`),
//! qui garde l'accueil de chaque langue, puis les pages lues.

use std::sync::OnceLock;

use paquets::prelude::json;

use crate::i18n::{Lang, tr};
use crate::pages::{self, Ctx};
use crate::routes::{Route, lang_link, link};
use crate::server;

pub const MANIFEST: &str = "/manifest.webmanifest";
pub const WORKER: &str = "/sw.js";

/// Le nom du site et de l'application dans chaque langue.
pub fn name(l: Lang) -> &'static str {
    tr(l, "Docs : apprendre à programmer")
}

/// Le manifeste : le nom, les textes et la page d'accueil de la langue `l`. Une seule
/// application (`id`), quelle que soit la langue.
pub fn manifest(l: Lang) -> String {
    let icon = |file: &str, sizes: &str, purpose: &str| json!({ "src": link(file), "sizes": sizes, "type": "image/png", "purpose": purpose });
    let screenshot = |kind: &str, sizes: &str, label: &str| {
        json!({
            "src": link(&format!("/screenshots/{}-{kind}.webp", l.code())),
            "sizes": sizes,
            "type": "image/webp",
            "form_factor": kind,
            "label": label,
        })
    };
    let shortcut = |title: &str, url: String| {
        json!({
            "name": title,
            "url": url,
            "icons": [{ "src": link("/icons/icon-192.png"), "sizes": "192x192", "type": "image/png" }],
        })
    };
    json!({
        "id": link("/"),
        "name": name(l),
        "short_name": "Docs",
        "description": l.pick(
            "Des documentations simples pour Python, JavaScript, TypeScript, Go, Ruby, Rust et Rythme.",
            "Simple documentation for Python, JavaScript, TypeScript, Go, Ruby, Rust and Rythme.",
            "Documentación sencilla para Python, JavaScript, TypeScript, Go, Ruby, Rust y Rythme.",
        ),
        "lang": l.code(),
        "dir": "ltr",
        "start_url": Route::Home.href(l),
        "scope": link("/"),
        "display": "standalone",
        "theme_color": "#0e0d12",
        "background_color": "#fbfaf7",
        "categories": ["education", "developer"],
        "icons": [
            icon("/icons/icon-192.png", "192x192", "any"),
            icon("/icons/icon-512.png", "512x512", "any"),
            icon("/icons/icon-maskable-512.png", "512x512", "maskable"),
        ],
        "screenshots": [
            screenshot("narrow", "780x1688", l.pick("L'accueil sur téléphone", "The home page on a phone", "La página de inicio en el teléfono")),
            screenshot("wide", "1280x800", l.pick("Un chapitre sur ordinateur", "A chapter on a computer", "Un capítulo en el ordenador")),
        ],
        "shortcuts": [
            shortcut(l.pick("Débuter", "Start here", "Empezar"), lang_link(l, "/debuter/")),
            shortcut(l.pick("Comparer les langages", "Compare the languages", "Comparar los lenguajes"), Route::Compare.href(l)),
            shortcut(l.pick("Glossaire", "Glossary", "Glosario"), lang_link(l, "/debuter/glossaire/")),
        ],
    })
    .to_string()
}

/// Ce que le navigateur garde dès la première visite : l'accueil et la page hors ligne de
/// chaque langue, avec leurs styles, leur script et leurs icônes. Pas les chapitres : il y
/// en a des centaines, chacun est gardé quand il est lu.
fn precache(version: &str) -> Vec<String> {
    let mut urls = Vec::new();
    for l in Lang::ALL {
        urls.extend([Route::Home.href(l), Route::Offline.href(l), lang_link(l, MANIFEST)]);
    }
    urls.extend(server::ASSETS.map(|file| link(&format!("/{file}?v={version}"))));
    urls.extend(["/assets/logo.svg", "/icons/icon-192.png"].map(link));
    urls
}

/// Le service worker. Le nom de son cache change avec le contenu du site.
pub fn worker(version: &str) -> String {
    let offline = json!({
        "fr": Route::Offline.href(Lang::Fr),
        "en": Route::Offline.href(Lang::En),
        "es": Route::Offline.href(Lang::Es),
    });
    include_str!("sw.js")
        .replace("__VERSION__", &json!(content_version(version)).to_string())
        .replace("__BASE__", &json!(link("/")).to_string())
        .replace("__PRECACHE__", &json!(precache(version)).to_string())
        .replace("__OFFLINE__", &offline.to_string())
}

/// L'empreinte de tout ce qui est publié : les fichiers de `public/`, les pages hors
/// chapitres telles qu'elles sont rendues, et chaque chapitre.
fn content_version(version: &str) -> &'static str {
    static VERSION: OnceLock<String> = OnceLock::new();
    VERSION.get_or_init(|| {
        let mut bytes = include_bytes!("sw.js").to_vec();
        for file in crate::export::files(&server::site_dir().join("public")) {
            bytes.extend(std::fs::read(file).unwrap_or_default());
        }
        for lang in Lang::ALL {
            bytes.extend(manifest(lang).into_bytes());
            for route in [Route::Home, Route::Offline, Route::Legal, Route::Compare] {
                let ctx = Ctx {
                    lang,
                    route,
                    origin: String::new(),
                    version: version.to_owned(),
                };
                bytes.extend(pages::render(&ctx).render().into_bytes());
            }
        }
        for doc in crate::library::all() {
            bytes.extend(doc.html.as_bytes());
        }
        server::version(&bytes)
    })
}
