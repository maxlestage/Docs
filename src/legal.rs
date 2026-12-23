//! Le texte des mentions légales et de la confidentialité, dans les trois langues. Il dit
//! ce que le site fait vraiment : à mettre à jour avec `public/site.js` (ce qui est
//! retenu dans le navigateur) et `src/pages.rs` (les polices).

use paquets::prelude::*;

use crate::i18n::Lang;
use crate::pages::REPO;

const GITHUB_PRIVACY: &str = "https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement";
const GOOGLE_PRIVACY: &str = "https://policies.google.com/privacy";

fn title(id: &str, text: &str) -> Element {
    h2().id(id.to_owned()).text(text.to_owned())
}

fn text(text: &str) -> Element {
    p().text(text.to_owned())
}

fn site(href: &str, text: &str) -> Element {
    a().href(href.to_owned())
        .attr("target", "_blank")
        .attr("rel", "noopener")
        .text(text.to_owned())
}

/// Les paragraphes de la page, sous son titre.
pub fn sections(l: Lang) -> Vec<Element> {
    vec![
        title("editeur", l.pick("Éditeur", "Publisher", "Editor")),
        text(l.pick(
            "Docs est conçu, développé et publié par Maxime Nathan Lestage.",
            "Docs is designed, developed and published by Maxime Nathan Lestage.",
            "Docs está diseñado, desarrollado y publicado por Maxime Nathan Lestage.",
        )),
        title("contact", l.pick("Contact", "Contact", "Contacto")),
        text(l.pick(
            "Une question, une erreur dans une page ? Écrivez un message public sur GitHub : ",
            "A question, a mistake in a page? Write a public message on GitHub: ",
            "¿Una pregunta, un error en una página? Escribe un mensaje público en GitHub: ",
        ))
        .child(site(
            &format!("{REPO}/issues"),
            l.pick(
                "les messages du projet Docs",
                "the messages of the Docs project",
                "los mensajes del proyecto Docs",
            ),
        ))
        .text("."),
        title("hebergement", l.pick("Hébergement", "Hosting", "Alojamiento")),
        text(l.pick(
            "Le site est hébergé par GitHub Pages : GitHub, Inc., 88 Colin P. Kelly Jr. Street, San Francisco, CA 94107, États-Unis.",
            "The site is hosted by GitHub Pages: GitHub, Inc., 88 Colin P. Kelly Jr. Street, San Francisco, CA 94107, USA.",
            "El sitio está alojado en GitHub Pages: GitHub, Inc., 88 Colin P. Kelly Jr. Street, San Francisco, CA 94107, Estados Unidos.",
        )),
        title("licence", l.pick("Licence", "Licence", "Licencia")),
        text(l.pick(
            "Tous droits réservés. Le code de ce site ne peut être ni copié ni réutilisé sans l'accord écrit de l'auteur.",
            "All rights reserved. The code of this site may not be copied or reused without the author's written permission.",
            "Todos los derechos reservados. El código de este sitio no se puede copiar ni reutilizar sin el permiso escrito del autor.",
        )),
        title("confidentialite", l.pick("Confidentialité", "Privacy", "Privacidad")),
        text(l.pick(
            "Pas de compte, pas de publicité, pas de mesure d'audience, et le site n'écrit aucun cookie. La recherche se fait dans votre navigateur : les mots cherchés ne sont pas envoyés.",
            "No account, no advertising, no audience measurement, and the site writes no cookie. The search runs in your browser: the words you look for are not sent.",
            "Sin cuenta, sin publicidad, sin medición de audiencia, y el sitio no escribe ninguna cookie. La búsqueda se hace en tu navegador: las palabras buscadas no se envían.",
        )),
        h3().id("appareil").text(l.pick(
            "Ce qui reste sur votre appareil",
            "What stays on your device",
            "Lo que se queda en tu dispositivo",
        )),
        ul().child(li().text(l.pick(
            "Vos choix : le thème clair ou sombre, et les langages affichés sur la page Comparer.",
            "Your choices: the light or dark theme, and the languages shown on the Compare page.",
            "Tus elecciones: el tema claro u oscuro y los lenguajes mostrados en la página Comparar.",
        )))
        .child(li().text(l.pick(
            "La liste des chapitres que vous avez marqués comme lus.",
            "The list of chapters you marked as read.",
            "La lista de los capítulos que marcaste como leídos.",
        )))
        .child(li().text(l.pick(
            "Une copie de l'accueil et des 150 dernières pages lues, pour les ouvrir sans réseau.",
            "A copy of the home page and of the last 150 pages you read, to open them without a network.",
            "Una copia de la página de inicio y de las últimas 150 páginas leídas, para abrirlas sin conexión.",
        ))),
        text(l.pick(
            "Le site n'envoie ces données nulle part. Pour les effacer, supprimez les données du site dans les réglages de votre navigateur.",
            "The site sends this data nowhere. To erase it, delete the site's data in your browser settings.",
            "El sitio no envía estos datos a ninguna parte. Para borrarlos, elimina los datos del sitio en los ajustes de tu navegador.",
        )),
        h3().id("ailleurs").text(l.pick(
            "Ce que d'autres reçoivent",
            "What others receive",
            "Lo que reciben otros",
        )),
        ul().child(
            li().text(l.pick(
                "GitHub, qui héberge le site, reçoit votre adresse IP et l'adresse de la page demandée. ",
                "GitHub, which hosts the site, receives your IP address and the address of the page you ask for. ",
                "GitHub, que aloja el sitio, recibe tu dirección IP y la dirección de la página pedida. ",
            ))
            .child(site(
                GITHUB_PRIVACY,
                l.pick(
                    "Sa politique de confidentialité",
                    "Its privacy statement",
                    "Su política de privacidad",
                ),
            ))
            .text("."),
        )
        .child(
            li().text(l.pick(
                "Google reçoit votre adresse IP : votre navigateur y télécharge les polices du site (Google Fonts). ",
                "Google receives your IP address: your browser downloads the site's fonts from it (Google Fonts). ",
                "Google recibe tu dirección IP: tu navegador descarga de allí las fuentes del sitio (Google Fonts). ",
            ))
            .child(site(
                GOOGLE_PRIVACY,
                l.pick(
                    "Sa politique de confidentialité",
                    "Its privacy policy",
                    "Su política de privacidad",
                ),
            ))
            .text("."),
        ),
    ]
}
