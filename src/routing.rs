//! Shared declarations for static generation, hydration and client navigation.
use std::collections::HashMap;
use std::rc::Rc;

use glory::prelude::*;
use glory::routing::{
    Location, MatchPlan, MemoryHistory, RouteDef, RouteKey, Router, RouterHandle, Routes,
    SlashPolicy,
};

use crate::{Locale, Route, SiteRoute};

pub const SCHEMA: &str = "glory-website-routing-v2";

fn sites() -> impl Iterator<Item = SiteRoute> {
    Route::ALL.into_iter().flat_map(|page| {
        Locale::ALL
            .into_iter()
            .map(move |locale| SiteRoute::new(locale, page))
    })
}

// Route definitions and the inverse lookup contain no per-request state.
thread_local! {
    #[cfg(test)]
    static BUILDS: std::cell::Cell<usize> = const {std::cell::Cell::new(0)};
    static TABLE: (Routes, HashMap<&'static str, SiteRoute>) = build_table();
}
pub fn routes() -> Routes {
    TABLE.with(|(routes, _)| routes.clone())
}

fn build_table() -> (Routes, HashMap<&'static str, SiteRoute>) {
    #[cfg(test)]
    BUILDS.with(|count| count.set(count.get() + 1));
    let mut lookup = HashMap::new();
    let mut builder = Routes::builder().slash_policy(SlashPolicy::Ignore);
    for site in sites() {
        let [canonical, alias] = site.keys();
        lookup.insert(canonical, site);
        lookup.insert(alias, site);
        let path = site.path();
        let index = format!("{path}index.html");
        builder = builder
            .root(RouteDef::new(RouteKey::<()>::new(canonical), path))
            .root(RouteDef::new(RouteKey::<()>::new(alias), index));
    }
    (builder.finish().expect("static website routes"), lookup)
}

pub fn site_route(location: &Location, plan: &MatchPlan) -> SiteRoute {
    if let Some(matched) = plan.chain.last()
        && let Some(site) = TABLE.with(|(_, sites)| sites.get(matched.id.0).copied())
    {
        return site;
    }
    let locale = Locale::for_path(location.path());
    SiteRoute::new(locale, Route::NotFound)
}

pub fn parse(target: &str) -> SiteRoute {
    let definitions = routes();
    let Ok(location) = Location::parse(if target.is_empty() { "/" } else { target }) else {
        return SiteRoute::new(Locale::default(), Route::NotFound);
    };
    let plan = definitions.resolve(&location).unwrap_or_default();
    site_route(&location, &plan)
}

// URL aliases and query/fragment changes share one language/chapter identity.
// Derive it directly from Router's snapshot rather than mirror a route Cage.
pub fn view(router: RouterHandle) -> impl Widget {
    widget(move |scope| {
        let observed = router.clone();
        let source = scope.bond(move || {
            let snapshot = observed.snapshot().expect("mounted website router");
            vec![site_route(snapshot.location(), &snapshot.plan)]
        });
        each(source)
            .key(|site| *site)
            .seed(crate::app::page)
            .show_in(scope)
    })
}

pub fn static_app(site: SiteRoute) -> impl Widget {
    widget(move |scope| {
        let definitions = routes();
        let router = Router::new(
            scope,
            definitions,
            Rc::new(MemoryHistory::new(
                Location::parse(&site.path()).expect("static site URL"),
            )),
        )
        .map_err(|error| glory::render::Error::Backend(error.to_string()))?;
        view(router.handle()).show_in(scope)
    })
}

#[test]
fn one_table_for_all_locales_and_aliases() {
    for site in sites() {
        assert_eq!(parse(&site.path()), site);
        assert_eq!(
            parse(&format!("{}index.html?q=1#section", site.path())),
            site
        );
        for locale in Locale::ALL {
            let target = SiteRoute::new(locale, site.page);
            assert_eq!(
                site.switch_path(locale, "?q=1", "#section"),
                format!("{}?q=1#section", target.path())
            );
            assert!(crate::metadata::head(site).contains(&crate::metadata::canonical(target)));
        }
        assert_eq!(
            parse(&format!("{}/missing?q=1#section", site.locale.prefix())),
            SiteRoute::new(site.locale, Route::NotFound)
        );
    }
    assert_eq!(BUILDS.with(std::cell::Cell::get), 1);
}
