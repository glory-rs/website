use crate::{Locale, Route, SiteRoute};

pub const ORIGIN: &str = "https://glory.taidge.org";

pub fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub fn canonical(route: SiteRoute) -> String {
    format!("{ORIGIN}{}", route.path())
}

pub(crate) struct PageHead {
    pub title: String,
    pub description: String,
    pub canonical: String,
    pub alternates: Vec<(&'static str, String)>,
}

fn alternates(page: Route) -> impl Iterator<Item = (&'static str, String)> {
    Locale::ALL
        .into_iter()
        .map(|locale| (locale.tag(), locale))
        .chain([("x-default", Locale::default())])
        .filter(move |_| page != Route::NotFound)
        .map(move |(tag, locale)| (tag, canonical(SiteRoute::new(locale, page))))
}

impl From<SiteRoute> for PageHead {
    fn from(site: SiteRoute) -> Self {
        Self {
            title: site.title(),
            description: site.description(),
            canonical: canonical(site),
            alternates: alternates(site.page).collect(),
        }
    }
}

pub fn head(route: SiteRoute) -> String {
    let page = PageHead::from(route);
    let title = escape(&page.title);
    let description = escape(&page.description);
    let canonical = page.canonical;
    let mut result = format!(
        "<title>{title}</title>\n<meta name=\"description\" content=\"{description}\" data-glory-site>\n<meta property=\"og:title\" content=\"{title}\" data-glory-site>\n<meta property=\"og:description\" content=\"{description}\" data-glory-site>\n<meta property=\"og:type\" content=\"website\">\n<meta property=\"og:url\" content=\"{canonical}\" data-glory-site>\n<link rel=\"canonical\" href=\"{canonical}\" data-glory-site>\n"
    );
    if page.alternates.is_empty() {
        result.push_str("<meta name=\"robots\" content=\"noindex\" data-glory-site>\n");
    }
    for (tag, href) in page.alternates {
        result.push_str(&format!(
            "<link rel=\"alternate\" hreflang=\"{tag}\" href=\"{href}\" data-glory-site>\n"
        ));
    }
    result
}

pub fn document(route: SiteRoute, html: &str) -> String {
    document_with_assets(route, html, "")
}

pub fn document_with_assets(route: SiteRoute, html: &str, assets: &str) -> String {
    let icon = crate::assets::media("glory.ico");
    let logo = crate::assets::media("glory.svg");
    let bootstrap = glory::routing::Bootstrap::new(
        &crate::routing::routes(),
        glory::routing::Location::parse(&route.path()).expect("static site URL"),
        crate::routing::SCHEMA,
    )
    .expect("website route bootstrap")
    .to_payload();
    format!(
        r##"<!doctype html>
<html lang="{}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="glory-render" content="ssr">
{}
<meta name="theme-color" content="#111225">
<link rel="icon" href="{icon}">
<link rel="icon" type="image/svg+xml" href="{logo}">
<style data-gly-base="v1">{}</style>
<link rel="stylesheet" href="{assets}/sapid.css">
<link rel="stylesheet" href="{assets}/site.css">
</head>
<body>
<div id="app">{html}</div>
<script id="glory-route-seed" type="text/plain">{bootstrap}</script>
<script type="module">import init from '{assets}/glory_website.js'; await init(); window.gloryReady = true;</script>
</body>
</html>
"##,
        route.locale.tag(),
        head(route),
        glory::html::BASE_CSS
    )
}

pub fn sitemap() -> String {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\" xmlns:xhtml=\"http://www.w3.org/1999/xhtml\">\n",
    );
    for page in Route::ALL {
        for locale in Locale::ALL {
            xml.push_str(&format!(
                "<url><loc>{}</loc>",
                canonical(SiteRoute::new(locale, page))
            ));
            for (tag, href) in alternates(page) {
                xml.push_str(&format!(
                    "<xhtml:link rel=\"alternate\" hreflang=\"{tag}\" href=\"{href}\"/>"
                ));
            }
            xml.push_str("</url>\n");
        }
    }
    xml.push_str("</urlset>\n");
    xml
}
