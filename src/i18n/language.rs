//! Stored choices are canonical. OS preferences may include regional subtags.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Locale {
    En,
    ZhTw,
    ZhCn,
    Ja,
    Ko,
}

impl Locale {
    pub const ALL: [Self; 5] = [Self::En, Self::ZhTw, Self::ZhCn, Self::Ja, Self::Ko];

    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::ZhTw => "zh-TW",
            Self::ZhCn => "zh-CN",
            Self::Ja => "ja",
            Self::Ko => "ko",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::ZhTw => "繁體中文",
            Self::ZhCn => "简体中文",
            Self::Ja => "日本語",
            Self::Ko => "한국어",
        }
    }

    fn detect(raw: &str) -> Option<Self> {
        let tag = normalize(raw);
        let mut parts = tag.split('-');
        let lang = parts.next()?;
        if parts
            .clone()
            .any(|s| s.is_empty() || s.len() > 8 || !s.bytes().all(|c| c.is_ascii_alphanumeric()))
        {
            return None;
        }
        match lang {
            "en" => Some(Self::En),
            "ja" => Some(Self::Ja),
            "ko" => Some(Self::Ko),
            "zh" => match parts.next()? {
                "hant" | "tw" | "hk" | "mo" => Some(Self::ZhTw),
                "hans" | "cn" | "sg" => Some(Self::ZhCn),
                _ => None,
            },
            _ => None,
        }
    }
}

fn normalize(tag: &str) -> String {
    tag.trim()
        .split(['.', '@'])
        .next()
        .unwrap_or_default()
        .replace('_', "-")
        .to_ascii_lowercase()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    Auto,
    Manual(Locale),
}

impl Language {
    pub fn parse(value: &str) -> Self {
        let normalized = normalize(value);
        Locale::ALL
            .into_iter()
            .find(|l| l.code().eq_ignore_ascii_case(&normalized))
            .map(Self::Manual)
            .unwrap_or_default()
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Manual(locale) => locale.code(),
        }
    }

    pub fn resolve<I, S>(self, system: impl FnOnce() -> I) -> Locale
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        match self {
            Self::Manual(locale) => locale,
            Self::Auto => system()
                .into_iter()
                .find_map(|tag| Locale::detect(tag.as_ref()))
                .unwrap_or(Locale::En),
        }
    }
}

#[test]
fn resolves_supported_preferences_in_order() {
    use Locale::*;
    for (tag, expected) in [
        ("zh_TW.UTF-8", ZhTw),
        ("zh-Hant-CN", ZhTw),
        ("zh-Hans-TW", ZhCn),
        ("ZH_hK@x", ZhTw),
        ("zh-MO", ZhTw),
        ("zh-SG", ZhCn),
        ("zh_CN", ZhCn),
        ("ja_JP", Ja),
        ("ko-KR", Ko),
        ("en-US", En),
        ("zh", En),
        ("C", En),
        ("POSIX", En),
        ("", En),
    ] {
        assert_eq!(Language::Auto.resolve(|| [tag]), expected, "{tag}");
    }
    assert_eq!(Language::Auto.resolve(Vec::<String>::new), En);
    assert_eq!(
        Language::Auto.resolve(|| ["de", "zh", "zh-x-tw", "ja--jp", "ko", "ja"]),
        Ko
    );
    assert_eq!(
        Language::Manual(Ja).resolve(|| -> Vec<String> { panic!("manual detection") }),
        Ja
    );
    for value in ["", "fr", "zh", "ja-JP", "auto"] {
        assert_eq!(Language::parse(value), Language::Auto);
    }
    assert_eq!(Language::parse("ZH_tw.UTF-8@foo"), Language::Manual(ZhTw));
}
