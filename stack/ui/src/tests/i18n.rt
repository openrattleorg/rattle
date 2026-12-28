use crate::i18n::Catalog;

fn catalog() -> Catalog {
    Catalog::new("en-US")
        .with("en", "title", "Welcome")
        .with("en-US", "save", "Save")
        .with("fr", "title", "Bienvenue")
        .with("fr-CA", "title", "Bienvenue au Canada")
        .with("fr", "empty", "")
}

#[test]
fn catalog_selects_exact_language_and_fallback_locales() {
    let catalog = catalog();
    assert_eq!(
        catalog.translate("fr-CA", "title"),
        Some("Bienvenue au Canada")
    );
    assert_eq!(catalog.translate("fr-FR", "title"), Some("Bienvenue"));
    assert_eq!(catalog.translate("fr-FR", "save"), Some("Save"));
    assert_eq!(catalog.translate("de-DE", "title"), Some("Welcome"));
    assert_eq!(catalog.translate("de-DE", "save"), Some("Save"));
    assert_eq!(catalog.translate("de-DE", "missing"), None);
    assert_eq!(catalog.translate("fr", "empty"), Some(""));
}

#[test]
fn catalog_normalizes_locale_names_and_replaces_messages() {
    let mut catalog = Catalog::new("EN_us").with("fr_CA", "title", "Bonjour");
    assert_eq!(catalog.translate("FR-ca", "title"), Some("Bonjour"));
    assert_eq!(
        catalog.insert("fr-CA", "title", "Salut"),
        Some("Bonjour".to_string())
    );
    assert_eq!(catalog.text("fr-CA", "title"), "Salut");
    assert_eq!(catalog.text("de", "missing"), "missing");
}

#[test]
fn word_order_per_locale() {
    let catalog = Catalog::new("en")
        .with("en", "greet", "Hello, {name}")
        .with("en", "welcome", "{greeting}, {name}!")
        .with("ja", "welcome", "{name}さん、{greeting}！");

    let vals = [("name", "Ada")];
    assert_eq!(catalog.format("en", "greet", &vals), "Hello, Ada");
    assert_eq!(catalog.format("de", "greet", &vals), "Hello, Ada");
    assert_eq!(catalog.format("de", "Hi, {name}", &vals), "Hi, Ada");

    let pair = [("greeting", "Hello"), ("name", "Ada")];
    assert_eq!(catalog.format("en", "welcome", &pair), "Hello, Ada!");
    assert_eq!(catalog.format("ja", "welcome", &pair), "Adaさん、Hello！");
}

#[test]
fn unknown_placeholders_stay() {
    let catalog = Catalog::new("en")
        .with("en", "missing", "Hello, {who}")
        .with("en", "empty", "a {} b");

    assert_eq!(
        catalog.format("en", "missing", &[("name", "Ada")]),
        "Hello, {who}"
    );
    assert_eq!(
        catalog.format("en", "empty", &[("", "X")]),
        "a {} b"
    );
}

#[test]
fn values_are_not_rescanned() {
    let catalog = Catalog::new("en")
        .with("en", "greet", "Hello, {name}")
        .with("en", "chain", "{a} and {b}");

    assert_eq!(
        catalog.format("en", "chain", &[("a", "{b}"), ("b", "Ada")]),
        "{b} and Ada"
    );
    assert_eq!(
        catalog.format("en", "greet", &[("name", "{name}")]),
        "Hello, {name}"
    );
}

#[test]
fn braces_escape() {
    let catalog = Catalog::new("en")
        .with("en", "braces", "{{name}} -> {{{name}}}, {{ok}}")
        .with("en", "partial", "empty {} and { open {name}");

    let vals = [("name", "Ada")];
    assert_eq!(
        catalog.format("en", "braces", &vals),
        "{name} -> {Ada}, {ok}"
    );
    assert_eq!(
        catalog.format("en", "partial", &vals),
        "empty {} and { open Ada"
    );
}
