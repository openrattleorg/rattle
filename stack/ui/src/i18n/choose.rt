//! Which of a catalog's locales a user gets, from the ones they ask for.

use super::{Catalog, language, normalize_locale};

impl Catalog {
    /// The catalog's locale for a user who reads `wanted`, the best first, as
    /// a browser's `navigator.languages` or an operating system lists them.
    ///
    /// Each wanted locale is tried whole and then with its last part taken off
    /// (`zh-Hant-TW`, `zh-Hant`, `zh`) before the next one is. A language
    /// alone, such as `pt`, also gets a regional one, such as `pt-BR`. When
    /// the catalog has none of them, the answer is its fallback locale.
    pub fn choose<'w>(&self, wanted: impl IntoIterator<Item = &'w str>) -> &str {
        for locale in wanted {
            let locale = normalize_locale(locale);
            let mut part = Some(locale.as_str());
            while let Some(name) = part {
                if let Some((found, _)) = self.messages.get_key_value(name) {
                    return found;
                }
                part = name.rsplit_once('-').map(|(shorter, _)| shorter);
            }
            if let Some(found) = self.messages.keys().find(|name| language(name) == Some(locale.as_str())) {
                return found;
            }
        }
        &self.fallback
    }
}
