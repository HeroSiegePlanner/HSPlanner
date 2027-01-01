//! Bundled interface translations. Saved Settings own the language preference;
//! this adapter publishes it to GPUI and pure presentation helpers alike.
use gpui_kit::{App, Global};
use std::{
    collections::HashMap,
    sync::{
        LazyLock,
        atomic::{AtomicU8, Ordering},
    },
};

static CURRENT: AtomicU8 = AtomicU8::new(Language::English as u8);
static COMPONENT_TRANSLATIONS: ComponentTranslations = ComponentTranslations;
static REGISTER_COMPONENT_TRANSLATIONS: std::sync::Once = std::sync::Once::new();
/// The placeholders of an error text that hold another error.
const INNER_ERRORS: [&str; 2] = ["error", "detail"];

static CATALOGS: LazyLock<[HashMap<String, String>; 4]> = LazyLock::new(|| {
    [
        include_str!("../locales/en.json"),
        include_str!("../locales/ko.json"),
        include_str!("../locales/ru.json"),
        include_str!("../locales/zh-CN.json"),
    ]
    .map(|source| serde_json::from_str(source).expect("valid bundled translations"))
});

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Language {
    #[default]
    English,
    Korean,
    Russian,
    Chinese,
}

impl Language {
    pub const ALL: [Self; 4] = [Self::English, Self::Korean, Self::Russian, Self::Chinese];

    /// Unknown or unsupported preferences safely retain the English interface.
    pub fn from_code(code: &str) -> Self {
        match code {
            "ko" => Self::Korean,
            "ru" => Self::Russian,
            "zh-CN" => Self::Chinese,
            _ => Self::English,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Korean => "ko",
            Self::Russian => "ru",
            Self::Chinese => "zh-CN",
        }
    }

    /// Autonyms remain recognizable after choosing an unfamiliar language.
    pub fn name(self) -> &'static str {
        text_for(self, "language.name")
    }
}

#[derive(Clone, Copy)]
pub struct Locale {
    language: Language,
}
impl Global for Locale {}
impl Locale {
    pub fn language(&self) -> Language {
        self.language
    }
}

// GPUI Kit's bundled catalog has no Korean/Russian. Its documented rust-i18n
// extension seam lets our JSON also translate standard controls and edit menus.
struct ComponentTranslations;
impl rust_i18n::Backend for ComponentTranslations {
    fn available_locales(&self) -> Vec<std::borrow::Cow<'_, str>> {
        Language::ALL
            .into_iter()
            .map(|language| language.code().into())
            .collect()
    }
    fn translate(&self, locale: &str, key: &str) -> Option<std::borrow::Cow<'_, str>> {
        lookup(
            &CATALOGS[Language::from_code(locale) as usize],
            &CATALOGS[0],
            key,
        )
        .map(Into::into)
    }
    fn messages_for_locale(
        &self,
        locale: &str,
    ) -> Option<Vec<(std::borrow::Cow<'_, str>, std::borrow::Cow<'_, str>)>> {
        Some(
            CATALOGS[Language::from_code(locale) as usize]
                .iter()
                .filter(|(key, _)| key.starts_with("component."))
                .map(|(key, value)| (key.as_str().into(), value.as_str().into()))
                .collect(),
        )
    }
}

pub fn language() -> Language {
    Language::ALL[CURRENT.load(Ordering::Relaxed) as usize]
}

/// Called on the UI thread when loading or editing Settings, before notifying
/// document observers. Changing presentation never edits a build or its history.
pub fn apply_language(code: &str, cx: &mut App) {
    REGISTER_COMPONENT_TRANSLATIONS.call_once(|| {
        gpui_kit::component::_rust_i18n_extend(&COMPONENT_TRANSLATIONS, "component");
    });
    let selected = Language::from_code(code);
    if cx
        .try_global::<Locale>()
        .is_some_and(|locale| locale.language == selected)
    {
        return;
    }
    CURRENT.store(selected as u8, Ordering::Relaxed);
    gpui_kit::component::set_locale(selected.code());
    cx.set_global(Locale { language: selected });
    cx.refresh_windows();
}

pub fn text_for(language: Language, key: &str) -> &'static str {
    lookup(&CATALOGS[language as usize], &CATALOGS[0], key).unwrap_or_else(|| {
        log::error!("Missing interface translation: {key}");
        "⟦missing translation⟧"
    })
}

fn lookup<'a>(
    catalog: &'a HashMap<String, String>,
    english: &'a HashMap<String, String>,
    key: &str,
) -> Option<&'a str> {
    catalog
        .get(key)
        .or_else(|| english.get(key))
        .map(String::as_str)
}

pub fn tr(key: &str) -> &'static str {
    text_for(language(), key)
}

/// Display adapter for data-driven labels. Unknown future game definitions
/// keep their source label while known labels share the interface catalogs.
pub fn tr_or<'a>(key: &str, fallback: &'a str) -> &'a str {
    lookup(&CATALOGS[language() as usize], &CATALOGS[0], key).unwrap_or(fallback)
}

/// Named substitutions allow translators to reorder a complete sentence.
/// Values are copied once and never interpreted as translation templates.
pub fn trf(key: &str, arguments: &[(&str, String)]) -> String {
    interpolate(tr(key), arguments)
}

/// Translates an error that a crate without translations words in English; an unknown
/// one stays as it is.
pub fn tr_error(error: &str) -> String {
    error_for(language(), error).unwrap_or_else(|| error.to_owned())
}

/// Of several texts that fit, the one that leaves the least to its placeholders is meant.
pub fn error_for(language: Language, error: &str) -> Option<String> {
    let (_, key, values) = CATALOGS[0]
        .iter()
        .filter(|(key, _)| key.contains(".error."))
        .filter_map(|(key, template)| {
            let values = values_in(template, error)?;
            let taken: usize = values.iter().map(|(_, value)| value.len()).sum();
            Some((taken, key, values))
        })
        .min()?;
    let values: Vec<_> = values
        .into_iter()
        .map(|(name, value)| {
            let inner = INNER_ERRORS
                .contains(&name)
                .then(|| error_for(language, value));
            (name, inner.flatten().unwrap_or_else(|| value.to_owned()))
        })
        .collect();
    Some(interpolate(text_for(language, key), &values))
}

/// What the placeholders of `template` stand for in `text`, if `text` was made from it.
fn values_in<'a>(template: &'a str, text: &'a str) -> Option<Vec<(&'a str, &'a str)>> {
    let mut parts = template.split('{').peekable();
    let mut rest = text.strip_prefix(parts.next()?)?;
    let mut values = vec![];
    while let Some(part) = parts.next() {
        let (name, literal) = part.split_once('}')?;
        let end = match parts.peek() {
            Some(_) => rest.find(literal)?,
            None => rest.strip_suffix(literal)?.len(),
        };
        values.push((name, &rest[..end]));
        rest = &rest[end + literal.len()..];
    }
    rest.is_empty().then_some(values)
}

fn interpolate(template: &str, arguments: &[(&str, String)]) -> String {
    let mut output = String::with_capacity(template.len());
    let mut remaining = template;
    while let Some(start) = remaining.find('{') {
        output.push_str(&remaining[..start]);
        let Some(end) = remaining[start..].find('}').map(|end| end + start) else {
            output.push_str(&remaining[start..]);
            return output;
        };
        let name = &remaining[start + 1..end];
        if let Some((_, value)) = arguments.iter().find(|(key, _)| *key == name) {
            output.push_str(value);
        } else {
            output.push_str(&remaining[start..=end]);
        }
        remaining = &remaining[end + 1..];
    }
    output.push_str(remaining);
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    /// Everything that an error text follows in the build crate.
    const ERROR_CALLS: [&str; 8] = [
        "Err(",
        "ok_or(",
        "ok_or_else(",
        "map_err(",
        "report(",
        "message:",
        "Error::Invalid =>",
        "Error::TooLarge =>",
    ];
    /// Printed to the terminal before the first window opens.
    const NEVER_SHOWN: [&str; 2] = [
        "Home directory is unavailable.",
        "Application data directory is unavailable.",
    ];

    fn placeholders(text: &str) -> BTreeSet<&str> {
        text.split('{')
            .skip(1)
            .filter_map(|part| part.split_once('}').map(|(name, _)| name))
            .collect()
    }

    #[test]
    fn all_languages_have_complete_matching_templates() {
        let english = &CATALOGS[0];
        for language in Language::ALL {
            let catalog = &CATALOGS[language as usize];
            assert_eq!(
                catalog.len(),
                english.len(),
                "{} key count",
                language.code()
            );
            for (key, source) in english {
                let translated = catalog
                    .get(key)
                    .unwrap_or_else(|| panic!("{}: missing {key}", language.code()));
                assert!(
                    !translated.trim().is_empty(),
                    "{}: empty {key}",
                    language.code()
                );
                assert_eq!(
                    placeholders(source),
                    placeholders(translated),
                    "{}: {key}",
                    language.code()
                );
            }
        }
    }

    #[test]
    fn defaults_and_unknown_preferences_use_english() {
        assert_eq!(Language::default(), Language::English);
        assert_eq!(Language::from_code("future-locale"), Language::English);
        for language in Language::ALL {
            assert_eq!(Language::from_code(language.code()), language);
            assert!(!language.name().is_empty());
        }
    }

    #[test]
    fn missing_translation_falls_back_to_english() {
        let incomplete = HashMap::new();
        assert_eq!(
            lookup(&incomplete, &CATALOGS[0], "settings.language"),
            Some("Language")
        );
        assert_eq!(text_for(Language::Korean, "settings.language"), "언어");
        assert_eq!(text_for(Language::Russian, "settings.language"), "Язык");
        assert_eq!(text_for(Language::Chinese, "settings.language"), "语言");
    }

    #[test]
    fn component_edit_menus_use_the_same_catalogs() {
        use rust_i18n::Backend;
        let backend = rust_i18n::NamespacedBackend::new(&COMPONENT_TRANSLATIONS, "component");
        assert_eq!(
            backend.translate("ko", "Input.Copy").as_deref(),
            Some("복사")
        );
        assert_eq!(
            backend.translate("ru", "Input.Paste").as_deref(),
            Some("Вставить")
        );
        assert_eq!(
            backend.translate("zh-CN", "Dialog.cancel").as_deref(),
            Some("取消")
        );
        assert_eq!(backend.available_locales().len(), 4);
    }

    #[test]
    fn interface_translation_calls_reference_existing_keys() {
        fn visit(directory: &std::path::Path) {
            for entry in std::fs::read_dir(directory).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    visit(&path);
                } else if path.extension().is_some_and(|extension| extension == "rs") {
                    let source = std::fs::read_to_string(&path).unwrap();
                    let production = source.split("#[cfg(test)]").next().unwrap();
                    for call in ["tr(", "trf(", "tr_or("] {
                        for (offset, _) in production.match_indices(call) {
                            if production[..offset]
                                .chars()
                                .next_back()
                                .is_some_and(|ch| ch.is_alphanumeric() || ch == '_')
                            {
                                continue;
                            }
                            let Some(part) = production[offset + call.len()..]
                                .trim_start()
                                .strip_prefix('"')
                            else {
                                continue;
                            };
                            let key = part.split('"').next().unwrap();
                            assert!(
                                CATALOGS[0].contains_key(key),
                                "{}: missing {key}",
                                path.display()
                            );
                        }
                    }
                }
            }
        }
        let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap();
        for name in ["app", "ui", "planner", "library", "notes"] {
            visit(&crates.join(name).join("src"));
        }
    }

    #[test]
    fn errors_are_translated_by_their_english_text() {
        let russian = |error| error_for(Language::Russian, error);

        assert_eq!(russian("Enter a name.").unwrap(), "Введите название.");
        assert_eq!(
            russian("Missing or invalid build field: level").unwrap(),
            "Поле билда отсутствует или некорректно: level"
        );
        assert_eq!(
            russian("Unknown section or line: Enter a name.").unwrap(),
            "Неизвестный раздел или строка: Enter a name."
        );
        assert_eq!(russian("Permission denied (os error 13)"), None);
        assert_eq!(tr_error("Permission denied"), "Permission denied");
    }

    #[test]
    fn an_error_inside_another_error_is_translated_too() {
        let error = "Cannot read /tmp/state.json: Folder no longer exists. at line 1 column 15. \
                     The original file is unchanged.";

        assert_eq!(
            error_for(Language::Russian, error).unwrap(),
            "Не удалось прочитать /tmp/state.json: Папка больше не существует. \
             (строка 1, столбец 15). Исходный файл не изменён."
        );
        assert_eq!(error_for(Language::English, error).unwrap(), error);

        let error = "Invalid library record “Season 11: Fire”: Invalid loadout collection.";
        assert_eq!(
            error_for(Language::Russian, error).unwrap(),
            "Некорректная запись библиотеки «Season 11: Fire»: Некорректный список наборов."
        );
    }

    /// `text` with "1" for every value in it.
    fn with_ones(text: &str) -> String {
        let mut parts = text.split('{');
        let start = parts.next().unwrap().to_owned();
        parts.fold(start, |text, part| {
            text + "1" + part.split_once('}').map_or(part, |(_, rest)| rest)
        })
    }

    /// The error texts of a source file, with "1" for every value in them.
    fn error_texts(source: &str) -> Vec<String> {
        let production = source.split("#[cfg(test)]").next().unwrap();
        let calls = ERROR_CALLS
            .iter()
            .flat_map(|call| production.match_indices(call));
        calls
            .filter_map(|(start, call)| {
                let mut rest = production[start + call.len()..].trim_start();
                if call == "report(" {
                    rest = rest.split_once(',')?.1.trim_start();
                }
                if let Some(closure) = rest.strip_prefix('|') {
                    rest = closure.split_once('|')?.1.trim_start();
                }
                for wrapper in ["{", "format!("] {
                    rest = rest.strip_prefix(wrapper).unwrap_or(rest).trim_start();
                }
                rest.strip_prefix('"')?.split('"').next().map(with_ones)
            })
            .collect()
    }

    fn untranslated(source: &str) -> BTreeSet<String> {
        let errors = CATALOGS[0].iter();
        let known: BTreeSet<_> = errors
            .filter(|(key, _)| key.contains(".error."))
            .map(|(_, text)| with_ones(text))
            .chain(NEVER_SHOWN.map(String::from))
            .collect();
        let texts = error_texts(source).into_iter();
        texts.filter(|text| !known.contains(text)).collect()
    }

    #[test]
    fn every_form_of_an_error_is_found_in_the_source() {
        let source = r#"
            return Err("One.".into());
            let two = map.get(id).ok_or("Two.")?;
            list.first().ok_or_else(|| "Three.".into())
            file.read().map_err(|_| "Four.")?;
            file.read().map_err(|error| {
                format!(
                    "Five {}: {error}. End.",
                    path.display()
                )
            })?;
            report(line, "Six".into(), false);
            _ => report(
                line,
                format!("Seven {name}"),
                true,
            ),
            Diagnostic { line: 0, message: "Eight".into() }
            Error::Invalid => "Nine.",
            #[cfg(test)]
            Err("Not shown.")
        "#;
        let mut texts = error_texts(source);
        texts.sort();
        assert_eq!(
            texts,
            [
                "Eight",
                "Five 1: 1. End.",
                "Four.",
                "Nine.",
                "One.",
                "Seven 1",
                "Six",
                "Three.",
                "Two."
            ]
        );
    }

    #[test]
    fn every_error_of_the_build_crate_is_translated() {
        let sources = concat!(env!("CARGO_MANIFEST_DIR"), "/../build/src");
        let mut missing = BTreeSet::new();
        for entry in std::fs::read_dir(sources).unwrap() {
            let source = std::fs::read_to_string(entry.unwrap().path()).unwrap();
            missing.extend(untranslated(&source));
        }
        assert!(missing.is_empty(), "no translation for {missing:#?}");

        // Close to a known text is not enough.
        let close = r#"Err(format!("Unknown stat: {name} in {section}"))"#;
        assert_eq!(untranslated(close), ["Unknown stat: 1 in 1".into()].into());
    }

    #[test]
    fn interpolation_reorders_arguments_without_reinterpreting_user_text() {
        assert_eq!(
            interpolate(
                "{count}: {name}",
                &[("name", "{count} 한글 中文".into()), ("count", "3".into())]
            ),
            "3: {count} 한글 中文"
        );
        assert_eq!(interpolate("{unknown}", &[]), "{unknown}");
    }
}
