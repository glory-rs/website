use std::rc::Rc;

use glory::i18n::{Args, Catalog, I18n};

macro_rules! languages {
    ($($(#[$attr:meta])* $name:ident => ($tag:literal, $prefix:literal, $native:literal)),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
        pub enum Locale { $($(#[$attr])* $name,)+ }
        impl Locale {
            pub const ALL: [Self; [$($tag),+].len()] = [$(Self::$name),+];
            pub fn tag(self) -> &'static str { match self { $(Self::$name => $tag,)+ } }
            pub fn prefix(self) -> &'static str { match self { $(Self::$name => $prefix,)+ } }
            pub fn native_name(self) -> &'static str { match self { $(Self::$name => $native,)+ } }
        }
        macro_rules! localized_keys {
            ($locale:expr, $page:ident) => {
                match $locale {
                    $(crate::Locale::$name => [
                        concat!($tag, ".", stringify!($page)),
                        concat!($tag, ".index.", stringify!($page))
                    ],)+
                }
            };
        }
        pub(crate) use localized_keys;
        thread_local! {
            static CATALOG: Rc<Catalog> = {
                let catalog = Catalog::new(Locale::default().tag(), [
                    $(($tag, include_str!(concat!("../locales/", $tag, ".ftl"))),)+
                ]).expect("valid embedded Fluent resources");
                assert!(catalog.validate_complete().is_empty(), "incomplete website translations");
                Rc::new(catalog)
            };
        }
    };
}

languages! {
    #[default] En => ("en", "", "English"),
    ZhCn => ("zh-CN", "/zh", "简体中文"),
}

impl Locale {
    pub(crate) fn for_path(path: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|locale| {
                !locale.prefix().is_empty()
                    && path
                        .strip_prefix(locale.prefix())
                        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
            })
            .unwrap_or_default()
    }
    pub fn context(self) -> I18n {
        I18n::new(
            catalog(),
            self.tag()
                .parse::<glory::i18n::Locale>()
                .expect("static locale"),
        )
    }
    pub fn text(self, key: &str) -> String {
        self.format(key, None)
    }
    pub fn format(self, key: &str, args: Option<&Args<'_>>) -> String {
        catalog()
            .format_exact(&self.tag().parse().expect("static locale"), key, args)
            .unwrap_or_else(|error| panic!("website translation {key}: {error}"))
    }
}

pub fn catalog() -> Rc<Catalog> {
    CATALOG.with(Rc::clone)
}
