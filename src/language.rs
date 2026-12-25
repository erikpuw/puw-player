pub const INSTALLED_FILE: &str = "language.txt";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    Vietnamese,
    English,
    Chinese,
    Korean,
    Japanese,
    Thai,
}

impl Language {
    pub const ALL: [Language; 6] = [
        Language::Vietnamese,
        Language::English,
        Language::Chinese,
        Language::Korean,
        Language::Japanese,
        Language::Thai,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Language::Vietnamese => "vi",
            Language::English => "en",
            Language::Chinese => "zh",
            Language::Korean => "ko",
            Language::Japanese => "ja",
            Language::Thai => "th",
        }
    }

    pub fn from_code(code: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|language| language.code() == code)
            .unwrap_or_default()
    }

    pub fn native_name(self) -> &'static str {
        match self {
            Language::Vietnamese => "Tiếng Việt",
            Language::English => "English",
            Language::Chinese => "简体中文",
            Language::Korean => "한국어",
            Language::Japanese => "日本語",
            Language::Thai => "ไทย",
        }
    }

    pub fn font_family(self) -> &'static str {
        match self {
            Language::Vietnamese | Language::English => "Segoe UI",
            Language::Chinese => "Microsoft YaHei UI",
            Language::Korean => "Malgun Gothic",
            Language::Japanese => "Yu Gothic UI",
            Language::Thai => "Leelawadee UI",
        }
    }

    pub fn installed() -> Self {
        std::env::current_exe()
            .and_then(|exe| std::fs::read_to_string(exe.with_file_name(INSTALLED_FILE)))
            .map(|code| Self::from_code(code.trim()))
            .unwrap_or_default()
    }
}
