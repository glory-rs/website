// All install panels share the same source; each chapter owns its feature list.
macro_rules! manifest {
    ($before:literal, $features:literal, $after:literal) => {
        concat!($before, r#"glory = { git = "https://github.com/glory-rs/glory", branch = "main", default-features = false"#, $features, " }", $after)
    };
}

mod architecture;
mod custom_widgets;
mod display;
mod docs;
mod home;
mod i18n;
mod not_found;
mod platforms;
mod reactivity;
mod ssr;
mod styling;
mod web;
mod widgets;

pub use architecture::architecture;
pub use custom_widgets::custom_widgets;
pub use display::display;
pub use docs::docs;
pub use home::home;
pub use i18n::i18n;
pub use not_found::not_found;
pub use platforms::platforms;
pub use reactivity::reactivity;
pub use ssr::ssr;
pub use styling::styling;
pub use web::web;
pub use widgets::widgets;

#[test]
#[ignore = "run through scripts/check-snippets.ps1"]
fn export_install_examples() {
    use std::fs;
    use std::path::PathBuf;
    let root = PathBuf::from(std::env::var_os("WEBSITE_SNIPPETS").unwrap());
    let web_example = format!(
        "{}\n#[cfg(target_arch=\"wasm32\")] mod browser {{ {} }}",
        custom_widgets::COUNTER,
        web::START
    );
    for (name, manifest, source) in [
        (
            "docs",
            docs::INSTALL,
            include_str!("../examples/getting_started.rs"),
        ),
        (
            "display",
            display::INSTALL,
            include_str!("../examples/display_label.rs"),
        ),
        (
            "i18n",
            i18n::INSTALL,
            include_str!("../examples/i18n_catalog.rs"),
        ),
        ("platforms", platforms::FEATURES, platforms::SHARED_COUNTER),
        ("web", web::CARGO, web_example.as_str()),
    ] {
        let dir = root.join(name);
        fs::create_dir_all(dir.join("src")).unwrap();
        let mut toml = String::new();
        if !manifest.starts_with("[package]") {
            toml = format!(
                "[package]\nname=\"example-{name}\"\nversion=\"0.1.0\"\nedition=\"2024\"\n"
            );
        }
        toml.push_str(manifest);
        if let Ok(path) = std::env::var("WEBSITE_LOCAL_GLORY") {
            toml = toml.replace(
                r#"git = "https://github.com/glory-rs/glory", branch = "main""#,
                &format!("path = {:?}", path),
            );
        }
        fs::write(dir.join("Cargo.toml"), toml).unwrap();
        fs::write(dir.join("src/lib.rs"), source).unwrap();
    }
    fs::create_dir_all(root.join("locales")).unwrap();
    for locale in ["en", "zh-CN"] {
        let file = format!("locales/demo.{locale}.ftl");
        fs::copy(&file, root.join(&file)).unwrap();
    }
    fs::write(
        root.join("Cargo.toml"),
        r#"[workspace]
resolver="3"
members=["docs","display","i18n","platforms","web"]
"#,
    )
    .unwrap();
}
