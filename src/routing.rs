//! Shared declarations for static generation, hydration and client navigation.
use std::rc::Rc;

use glory::prelude::*;
use glory::routing::{
    Location, MatchPlan, MemoryHistory, RouteDef, RouteKey, Router, RouterHandle, Routes,
    SlashPolicy,
};

use crate::{Locale, Route, SiteRoute};

pub const SCHEMA: &str = "glory-website-routing-v1";

fn sites() -> impl Iterator<Item = SiteRoute> {
    Route::ALL.into_iter().flat_map(|page| {
        Locale::ALL
            .into_iter()
            .map(move |locale| SiteRoute::new(locale, page))
    })
}

pub fn routes() -> Routes {
    let mut builder = Routes::builder().slash_policy(SlashPolicy::Ignore);
    for site in sites() {
        let [canonical, alias] = site.keys();
        let path = site.path();
        let index = format!("{path}index.html");
        builder = builder
            .root(RouteDef::new(RouteKey::<()>::new(canonical), path))
            .root(RouteDef::new(RouteKey::<()>::new(alias), index));
    }
    builder.finish().expect("static website routes")
}

pub fn site_route(location: &Location, plan: &MatchPlan) -> SiteRoute {
    if let Some(matched) = plan.chain.last()
        && let Some(site) = sites().find(|site| site.keys().contains(&matched.id.0))
    {
        return site;
    }
    let path = location.path();
    let locale = if path == "/zh" || path.starts_with("/zh/") {
        Locale::ZhCn
    } else {
        Locale::En
    };
    SiteRoute::new(locale, Route::NotFound)
}

pub fn parse(target: &str) -> SiteRoute {
    let definitions = routes();
    let Ok(location) = Location::parse(if target.is_empty() { "/" } else { target }) else {
        return SiteRoute::new(Locale::En, Route::NotFound);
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
            definitions.clone(),
            Rc::new(MemoryHistory::new(
                Location::parse(&site.path()).expect("static site URL"),
            )),
        )
        .map_err(|error| glory::render::Error::Backend(error.to_string()))?;
        view(router.handle()).show_in(scope)
    })
}
