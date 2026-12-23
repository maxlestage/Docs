//! Le serveur : une `paquets::App` avec les pages, l'index de recherche, le plan du site
//! pour les moteurs de recherche et l'application installable. Les fichiers statiques
//! (styles, script, logo) viennent de `public/`, que Paquets sert depuis le dossier
//! courant.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use paquets::prelude::*;

use crate::i18n::Lang;
use crate::pages::{self, Ctx};
use crate::pwa::{MANIFEST, WORKER};
use crate::routes::{Route, base, link};

/// Les fichiers de `public/` dont la version est ajoutée à leurs liens (`?v=`).
pub const ASSETS: [&str; 2] = ["site.css", "site.js"];

pub struct Site {
    /// L'adresse publique, avec le chemin de base (`SITE_URL`) ; `None` : celle de
    /// chaque requête.
    pub site_url: Option<String>,
    pub version: String,
}

/// Le dossier du site : `SITE_DIR`, le dossier courant s'il a `public/`, sinon celui du
/// paquet.
pub fn site_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("SITE_DIR") {
        return std::path::absolute(&dir).unwrap_or_else(|_| PathBuf::from(dir));
    }
    if Path::new("public").is_dir() {
        return PathBuf::from(".");
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// FNV-1a : assez pour distinguer deux versions d'un fichier.
pub fn version(bytes: &[u8]) -> String {
    let h = bytes.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{h:016x}")[..10].to_owned()
}

impl Site {
    pub fn load(site_url: Option<String>) -> Site {
        let public = site_dir().join("public");
        let mut bytes = Vec::new();
        for file in ASSETS {
            bytes.extend(std::fs::read(public.join(file)).unwrap_or_default());
        }
        let site_url = site_url
            .map(|u| u.trim().trim_end_matches('/').to_owned())
            .filter(|u| !u.is_empty());
        Site {
            site_url,
            version: version(&bytes),
        }
    }

    fn origin(&self, req: &Request) -> String {
        if let Some(url) = &self.site_url {
            return url.clone();
        }
        let header = |name: &str| {
            req.header(name)
                .map(|v| v.split(',').next().unwrap_or("").trim().to_owned())
        };
        let host = header("x-forwarded-host")
            .or_else(|| header("host"))
            .unwrap_or_else(|| "localhost".into());
        if host.is_empty()
            || !host
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':'))
        {
            return format!("http://localhost{}", base());
        }
        let proto = if header("x-forwarded-proto").as_deref() == Some("https") {
            "https"
        } else {
            "http"
        };
        format!("{proto}://{host}{}", base())
    }

    fn ctx(&self, req: &Request, lang: Lang, route: Route) -> Ctx {
        Ctx {
            lang,
            route,
            origin: self.origin(req),
            version: self.version.clone(),
        }
    }
}

/// Le contenu de `<meta name="viewport">` : jusqu'aux bords d'un téléphone à encoche
/// (`site.css` y laisse la marge, `env(safe-area-inset-*)`).
const VIEWPORT: &str = "width=device-width, initial-scale=1";

/// La page, avec un `viewport` qui va jusqu'aux bords (Paquets écrit toujours le sien).
async fn edge_to_edge(mut res: Response) -> Response {
    let html = res
        .get_header("content-type")
        .is_some_and(|t| t.starts_with("text/html"));
    if !html {
        return res;
    }
    match std::mem::replace(res.body_mut(), paquets::vitesse::Body::empty())
        .to_bytes()
        .await
    {
        Ok(bytes) => {
            let page =
                String::from_utf8_lossy(&bytes).replacen(VIEWPORT, &format!("{VIEWPORT}, viewport-fit=cover"), 1);
            res.html(page)
        }
        Err(_) => res.status(500),
    }
}

/// Une page : `/`, `/comparer/`, `/{parcours}/`, `/{parcours}/{page}/`, et les mêmes
/// derrière `/en` et `/es`.
fn page(site: &Site, req: &Request) -> Response {
    let path = req.path();
    let (lang, route) = Route::parse(path);
    if route == Route::NotFound {
        return not_found(site, req);
    }
    if !path.ends_with('/') {
        let query = req.uri().query().map(|q| format!("?{q}")).unwrap_or_default();
        return Redirect::permanent(format!("{}/{query}", link(path))).into_response();
    }
    pages::render(&site.ctx(req, lang, route))
        .into_response()
        .header("cache-control", "no-cache")
}

fn not_found(site: &Site, req: &Request) -> Response {
    let (lang, _) = Route::parse(req.path());
    pages::not_found(&site.ctx(req, lang, Route::NotFound)).into_response()
}

/// `/search.json` (et `/en/search.json`, `/es/search.json`) : l'index de la recherche,
/// téléchargé une fois par le navigateur.
fn search(_site: &Site, req: &Request) -> Response {
    let lang = req
        .path()
        .trim_start_matches('/')
        .split('/')
        .next()
        .and_then(Lang::from_prefix)
        .unwrap_or(Lang::Fr);
    Response::new()
        .header("content-type", "application/json; charset=utf-8")
        .header("cache-control", "public, max-age=300")
        .send(crate::library::search_index(lang))
}

fn sitemap(site: &Site, req: &Request) -> Response {
    let origin = site.origin(req);
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\" xmlns:xhtml=\"http://www.w3.org/1999/xhtml\">\n",
    );
    for route in Route::all() {
        let alternates: String = Lang::ALL
            .iter()
            .map(|l| {
                format!(
                    r#"<xhtml:link rel="alternate" hreflang="{}" href="{origin}{}"/>"#,
                    l.code(),
                    route.path(*l)
                )
            })
            .collect();
        for lang in Lang::ALL {
            xml.push_str(&format!(
                "<url><loc>{origin}{}</loc>{alternates}</url>\n",
                route.path(lang)
            ));
        }
    }
    xml.push_str("</urlset>\n");
    Response::new()
        .header("content-type", "application/xml; charset=utf-8")
        .send(xml)
}

fn robots(site: &Site, req: &Request) -> Response {
    Response::new()
        .header("content-type", "text/plain; charset=utf-8")
        .send(format!(
            "User-agent: *\nAllow: /\n\nSitemap: {}/sitemap.xml\n",
            site.origin(req)
        ))
}

fn route(app: &mut App, path: &str, site: &Arc<Site>, handler: fn(&Site, &Request) -> Response) {
    let site = site.clone();
    app.get(path, move |req: Request| {
        let site = site.clone();
        async move { edge_to_edge(handler(&site, &req)).await }
    });
}

/// `/manifest.webmanifest` (et `/en/…`, `/es/…`) : l'application, dans sa langue.
fn manifest(_site: &Site, req: &Request) -> Response {
    let (lang, _) = Route::parse(req.path());
    Response::new()
        .header("content-type", "application/manifest+json")
        .header("cache-control", "no-cache")
        .send(crate::pwa::manifest(lang))
}

/// `/sw.js` : le service worker, qui garde les pages lues.
fn worker(site: &Site, _req: &Request) -> Response {
    Response::new()
        .header("content-type", "text/javascript; charset=utf-8")
        .header("cache-control", "no-cache")
        .send(crate::pwa::worker(&site.version))
}

/// L'application, prête à lancer ou à tester.
pub fn app(site: Arc<Site>) -> App {
    let mut app = App::new();
    for path in ["/search.json", "/en/search.json", "/es/search.json"] {
        route(&mut app, path, &site, search);
    }
    route(&mut app, "/sitemap.xml", &site, sitemap);
    route(&mut app, "/robots.txt", &site, robots);
    // Installable sur téléphone et ordinateur, lisible hors ligne.
    for lang in Lang::ALL {
        route(&mut app, &format!("{}{MANIFEST}", lang.prefix()), &site, manifest);
    }
    route(&mut app, WORKER, &site, worker);
    for path in ["/", "/:a", "/:a/:b", "/:a/:b/:c"] {
        route(&mut app, path, &site, page);
    }
    let fallback = site.clone();
    app.fallback(move |req: Request| {
        let site = fallback.clone();
        async move { edge_to_edge(not_found(&site, &req)).await }
    });
    app
}

/// `cargo run` : le serveur, sur `PORT` (Heroku) ou 3000.
pub fn run() -> io::Result<()> {
    crate::routes::set_base(&std::env::var("BASE_PATH").unwrap_or_default());
    let dir = site_dir();
    if dir != Path::new(".") {
        std::env::set_current_dir(&dir)?;
    }
    let pages = crate::library::all().len();
    println!("   {pages} pages, prêtes");
    app(Arc::new(Site::load(std::env::var("SITE_URL").ok()))).run()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_change_with_the_content() {
        assert_eq!(version(b"a").len(), 10);
        assert_ne!(version(b"a"), version(b"b"));
    }
}
