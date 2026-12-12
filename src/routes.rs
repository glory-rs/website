use crate::Locale;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SiteRoute {
    pub locale: Locale,
    pub page: Route,
}

impl SiteRoute {
    pub const fn new(locale: Locale, page: Route) -> Self {
        Self { locale, page }
    }
    pub fn parse(path: &str) -> Self {
        crate::routing::parse(path)
    }
    pub fn path(self) -> String {
        match self.locale {
            Locale::En => self.page.path().to_owned(),
            Locale::ZhCn => format!("/zh{}", self.page.path()),
        }
    }
    pub fn title(self) -> String {
        self.page.title(self.locale)
    }
    pub fn description(self) -> String {
        self.page.description(self.locale)
    }
    /// Replace only the language/path, retaining the navigation context.
    pub fn switch_path(self, search: &str, hash: &str) -> String {
        format!(
            "{}{}{}",
            Self::new(self.locale.other(), self.page).path(),
            search,
            hash
        )
    }
}

impl From<Route> for SiteRoute {
    fn from(page: Route) -> Self {
        Self::new(Locale::En, page)
    }
}

// The page name also supplies stable router IDs for the canonical path and its alias.
macro_rules! pages {
    ($($(#[$attr:meta])* $page:ident => ($path:literal, $title:literal, $description:literal)),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
        pub enum Route { $($(#[$attr])* $page,)+ NotFound }

        impl Route {
            pub const ALL: [Self; [$(stringify!($page)),+].len()] = [$(Self::$page),+];

            pub fn path(self) -> &'static str {
                match self { $(Self::$page => $path,)+ Self::NotFound => "/404.html" }
            }

            pub fn title(self, locale: Locale) -> String {
                locale.text(match self { $(Self::$page => $title,)+ Self::NotFound => "meta-page-not-found-glory" })
            }

            pub fn description(self, locale: Locale) -> String {
                locale.text(match self { $(Self::$page => $description,)+ Self::NotFound => "meta-the-requested-glory-documentation-page-could-not-be-found" })
            }
        }

        impl SiteRoute {
            pub(crate) fn keys(self) -> [&'static str; 2] {
                match (self.page, self.locale) {
                    $(
                        (Route::$page, Locale::En) => [stringify!($page), concat!("index.", stringify!($page))],
                        (Route::$page, Locale::ZhCn) => [concat!("zh.", stringify!($page)), concat!("zh.index.", stringify!($page))],
                    )+
                    (Route::NotFound, _) => unreachable!("fallback pages have no router definition"),
                }
            }
        }
    };
}

pages! {
    #[default]
    Home => ("/", "meta-glory-semantic-ui-in-rust", "meta-learn-glory-s-semantic-ui-architecture-fine-grained-reactivity"),
    Docs => ("/docs/", "meta-get-started-glory", "meta-install-glory-build-your-first-semantic-widget-and-choose"),
    Architecture => ("/docs/architecture/", "meta-architecture-and-design-glory", "meta-understand-glory-s-retained-semantic-tree-typed-patches-explicit"),
    Reactivity => ("/docs/reactivity/", "meta-fine-grained-reactivity-glory", "meta-owned-cage-bond-and-vary-values-provide-explicit-fine"),
    Display => ("/docs/display/", "display-meta-title", "display-meta-description"),
    Widgets => ("/docs/widgets/", "meta-built-in-widgets-glory", "meta-compose-interfaces-with-glory-s-built-in-semantic-elements"),
    CustomWidgets => ("/docs/custom-widgets/", "meta-writing-custom-widgets-glory", "meta-implement-the-widget-trait-own-reactive-state-handle-semantic"),
    Styling => ("/docs/styling/", "meta-styling-and-assets-glory", "meta-use-typed-styles-external-css-and-bounded-stylesheets-across"),
    I18n => ("/docs/i18n/", "i18n-meta-title", "i18n-meta-description"),
    Web => ("/docs/web/", "meta-web-applications-glory", "meta-launch-and-hydrate-a-glory-application-in-a-webassembly"),
    Ssr => ("/docs/ssr/", "meta-ssr-and-hydration-glory", "meta-render-static-html-create-hydration-snapshots-transfer-resources-and"),
    Platforms => ("/docs/platforms/", "meta-cross-platform-applications-glory", "meta-share-glory-widgets-across-web-ssr-and-apace-desktop"),
}

impl Route {
    pub fn parse(path: &str) -> Self {
        crate::routing::parse(path).page
    }
}
