//! English is the source language; the key is the English text itself.
//!
//! A language is one file in `lang/` plus one line in `LOCALES`. The file holds `@meta = value` lines (how the language
//! names its days and months, which plural rule it follows) and `English = translation` lines. Forms of a number
//! are a line with `one|many` as the key and one form per `|` as the value. The number goes in front, or where a form has `{}`.
//!
//! The `@add_` lines are what somebody writes in that language when they add an appointment or a timer: words or phrases with
//! commas between them. They are understood next to the English ones.
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::OnceLock;

/// What the user's setting says to follow the system.
pub const AUTO: &str = "auto";

/// The one that is always there, and the one every text falls back to.
const SOURCE: usize = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Rule {
    /// Always the same.
    One,
    /// `1` against the rest.
    OneOther,
    /// 0 and 1 against the rest.
    French,
    /// 1, 2-4, the rest.
    Czech,
    /// 1, 2-4, the rest, with the teens as the rest.
    Polish,
    /// 1 and 21, 2-4 and 22-24, the rest, with the teens as the rest.
    EastSlavic,
}
impl Rule {
    fn form(self, n: u64) -> usize {
        match (self, n % 10, n % 100) {
            (Rule::One, ..) => 0,
            (Rule::OneOther, ..) => (n != 1) as usize,
            (Rule::French, ..) => (n > 1) as usize,
            (Rule::Czech, ..) => match n {
                1 => 0,
                2..=4 => 1,
                _ => 2,
            },
            (Rule::Polish, ..) if n == 1 => 0,
            (Rule::EastSlavic, 1, t) if t != 11 => 0,
            (Rule::Polish | Rule::EastSlavic, 2..=4, t) if !(12..=14).contains(&t) => 1,
            (Rule::Polish | Rule::EastSlavic, ..) => 2,
        }
    }
    #[cfg(test)]
    fn forms(self) -> usize {
        match self {
            Rule::One => 1,
            Rule::OneOther | Rule::French => 2,
            Rule::Czech | Rule::Polish | Rule::EastSlavic => 3,
        }
    }
}

type Phrases = Vec<&'static str>;
/// What somebody writes to add something, see `quickadd`.
#[derive(Default)]
pub struct Words {
    pub today: Phrases,
    pub tomorrow: Phrases,
    pub after_tomorrow: Phrases,
    /// From Monday on.
    pub days: Vec<Phrases>,
    /// Those of the days that are also ordinary words.
    pub short: Phrases,
    /// Stand before a day or a time and go with it, such as "on".
    pub joiners: Phrases,
    /// Those of them that only stand before a time.
    pub at: Phrases,
    pub am: Phrases,
    pub pm: Phrases,
    /// Between the hour and the minutes, or after the hour, such as `h` in `15h30`.
    pub clock: Phrases,
    /// Written together with a day or a time in front of them, such as the `に` of `明日に`.
    pub particles: Phrases,
    /// Words are not kept apart.
    pub no_spaces: bool,
    pub hours: Phrases,
    pub minutes: Phrases,
    pub seconds: Phrases,
    pub timer: Phrases,
}
impl Words {
    fn set(&mut self, name: &str, value: &'static str) {
        let list = |v: &'static str| v.split(',').map(str::trim).filter(|w| !w.is_empty()).collect::<Phrases>();
        let to = match name {
            "today" => &mut self.today,
            "tomorrow" => &mut self.tomorrow,
            "after_tomorrow" => &mut self.after_tomorrow,
            "days" => return self.days = value.split('|').map(list).collect(),
            "short" => &mut self.short,
            "joiners" => &mut self.joiners,
            "at" => &mut self.at,
            "am" => &mut self.am,
            "pm" => &mut self.pm,
            "clock" => &mut self.clock,
            "particles" => &mut self.particles,
            "spaces" => return self.no_spaces = value == "no",
            "hours" => &mut self.hours,
            "minutes" => &mut self.minutes,
            "seconds" => &mut self.seconds,
            "timer" => &mut self.timer,
            _ => return,
        };
        *to = list(value);
    }
}

/// What the `@` lines at the top of a file say.
struct Head {
    name: &'static str,
    /// What Windows calls it, such as `pl`, or `zh-TW` and `zh-HK`. The code, when the file does not say.
    tags: Vec<&'static str>,
    rule: Rule,
    decimal_comma: bool,
    /// `{}%`, unless the sign stands elsewhere.
    percent: &'static str,
    /// How a date is written, with `{weekday}`, `{day}` and `{month}`.
    long_date: &'static str,
    /// The same with `{month}` and `{year}`.
    month_year: &'static str,
    months: Vec<&'static str>,
    months_nominative: Vec<&'static str>,
    days: Vec<&'static str>,
    days_short: Vec<&'static str>,
    /// What stands for days, hours, minutes and seconds.
    units: Vec<&'static str>,
    words: Words,
}
struct Texts {
    one: HashMap<&'static str, &'static str>,
    forms: HashMap<&'static str, Vec<&'static str>>,
}

fn list(v: &'static str) -> Vec<&'static str> {
    v.split('|').map(str::trim).collect()
}

/// The `key = value` lines that begin with `@`, or the others.
fn lines(source: &'static str, head: bool) -> impl Iterator<Item = (&'static str, &'static str)> {
    let lines = source.lines().skip_while(move |l| !head && l.starts_with('@')).take_while(move |l| !head || l.starts_with('@'));
    lines.filter_map(|l| l.trim_start_matches('@').split_once(" = ")).map(|(k, v)| (k, v.trim()))
}

impl Head {
    fn parse(source: &'static str) -> Head {
        let mut c = Head {
            name: "",
            tags: vec![],
            rule: Rule::OneOther,
            decimal_comma: false,
            percent: "{}%",
            long_date: "{weekday}, {month} {day}",
            month_year: "{month} {year}",
            months: vec![],
            months_nominative: vec![],
            days: vec![],
            days_short: vec![],
            units: vec![],
            words: Words::default(),
        };
        for (key, value) in lines(source, true) {
            match key {
                "name" => c.name = value,
                "tags" => c.tags = list(value),
                "plural" => {
                    c.rule = match value {
                        "one" => Rule::One,
                        "french" => Rule::French,
                        "czech" => Rule::Czech,
                        "polish" => Rule::Polish,
                        "east-slavic" => Rule::EastSlavic,
                        _ => Rule::OneOther,
                    }
                }
                "decimal" => c.decimal_comma = value == ",",
                "percent" => c.percent = value,
                "long_date" => c.long_date = value,
                "month_year" => c.month_year = value,
                "months" => c.months = list(value),
                "months_nominative" => c.months_nominative = list(value),
                "days" => c.days = list(value),
                "days_short" => c.days_short = list(value),
                "units" => c.units = list(value),
                k => {
                    if let Some(k) = k.strip_prefix("add_") {
                        c.words.set(k, value);
                    }
                }
            }
        }
        c
    }
}
impl Texts {
    fn parse(source: &'static str) -> Texts {
        let (forms, one): (Vec<_>, Vec<_>) = lines(source, false).partition(|(k, _)| k.contains('|'));
        Texts { one: one.into_iter().collect(), forms: forms.into_iter().map(|(k, v)| (k, list(v))).collect() }
    }
}

pub struct Locale {
    /// What the settings file and `--render` call it, such as `pl`.
    pub code: &'static str,
    source: &'static str,
    /// Read when they are needed: of most languages that is only the head, to find the one Windows is in.
    head: OnceLock<Head>,
    texts: OnceLock<Texts>,
}
impl Locale {
    const fn new(code: &'static str, source: &'static str) -> Locale {
        Locale { code, source, head: OnceLock::new(), texts: OnceLock::new() }
    }
    fn head(&self) -> &Head {
        self.head.get_or_init(|| Head::parse(self.source))
    }
    fn texts(&self) -> &Texts {
        self.texts.get_or_init(|| Texts::parse(self.source))
    }
    pub fn words(&self) -> &Words {
        &self.head().words
    }
    /// In its own language, as the list of languages shows it.
    pub fn name(&self) -> &'static str {
        self.head().name
    }
}

macro_rules! languages {
    ($($code:literal)*) => {
        static LOCALES: [Locale; [$($code),*].len()] = [$(Locale::new($code, include_str!(concat!("lang/", $code, ".txt")))),*];
    };
}
// English first, then by name. A new language is added here and gets its file in `lang/`.
languages!("en" "cs" "de" "es" "fr" "it" "hu" "pl" "pt" "vi" "tr" "ru" "ja" "zh-cn" "zh-tw" "ko");

pub fn locales() -> &'static [Locale] {
    &LOCALES
}
pub fn find(code: &str) -> Option<&'static Locale> {
    LOCALES.iter().find(|l| l.code == code)
}

static LANGUAGE: AtomicUsize = AtomicUsize::new(SOURCE);

fn current() -> &'static Locale {
    &LOCALES[LANGUAGE.load(Ordering::Relaxed)]
}

/// An unknown code leaves the language English.
pub fn set_language(code: &str) {
    LANGUAGE.store(LOCALES.iter().position(|l| l.code == code).unwrap_or(SOURCE), Ordering::Relaxed);
}
pub fn language_code() -> &'static str {
    current().code
}
/// The tag of the language in use, for what draws the letters: the same sign looks different in Chinese and Japanese.
pub fn tag() -> &'static str {
    current().head().tags.first().copied().unwrap_or(language_code())
}
/// Which of the languages Windows means by a name such as `pl-PL`.
fn place(name: &str) -> Option<usize> {
    let name = name.to_ascii_lowercase().replace('_', "-");
    let fits = |tag: &str| name.strip_prefix(tag.to_ascii_lowercase().as_str()).is_some_and(|rest| rest.is_empty() || rest.starts_with('-')).then_some(tag.len());
    // The most precise one: `zh-TW` rather than `zh`.
    let best = |l: &Locale| if l.head().tags.is_empty() { fits(l.code) } else { l.head().tags.iter().filter_map(|t| fits(t)).max() };
    LOCALES.iter().enumerate().filter_map(|(i, l)| Some((best(l)?, i))).max_by_key(|x| x.0).map(|x| x.1)
}
/// The language Windows shows itself in, by its name there. English if it is none of ours.
pub fn detect(name: &str) -> &'static str {
    LOCALES[place(name).unwrap_or(SOURCE)].code
}
/// The languages somebody has a keyboard for, one bit for each.
static TYPED: AtomicU64 = AtomicU64::new(0);

/// Sets the languages the user writes in, by their names in Windows. They need not be the one on the screen.
pub fn set_typed(names: &[String]) {
    TYPED.store(names.iter().filter_map(|n| place(n)).fold(0, |all, i| all | 1 << i), Ordering::Relaxed);
}
/// What the user chose, or the language of the system for `auto` and for what is no longer known.
pub fn resolve(setting: &str, system: &str) -> &'static str {
    find(setting).or_else(|| find(system)).unwrap_or(&LOCALES[SOURCE]).code
}
pub fn decimal_comma() -> bool {
    current().head().decimal_comma
}

pub fn tr(en: &'static str) -> &'static str {
    current().texts().one.get(en).copied().unwrap_or(en)
}
/// Translations for fork-specific texts across all supported UI languages, without altering upstream `.txt` catalogues.
pub fn local(en: &'static str) -> &'static str {
    let lang = language_code();
    match (en, lang) {
        ("Mod & credits", "vi") => "Bản mod & bản quyền",
        ("Mod & credits", "cs") => "Úprava a autoři",
        ("Mod & credits", "de") => "Mod & Urheberrecht",
        ("Mod & credits", "es") => "Mod y créditos",
        ("Mod & credits", "fr") => "Mod et crédits",
        ("Mod & credits", "hu") => "Mod és készítők",
        ("Mod & credits", "it") => "Mod e crediti",
        ("Mod & credits", "ja") => "Mod とクレジット",
        ("Mod & credits", "ko") => "모드 및 저작권",
        ("Mod & credits", "pl") => "Modyfikacja i autorzy",
        ("Mod & credits", "pt") => "Mod e créditos",
        ("Mod & credits", "ru") => "Мод и авторы",
        ("Mod & credits", "tr") => "Mod ve emeği geçenler",
        ("Mod & credits", "zh-cn") => "修改版与版权",
        ("Mod & credits", "zh-tw") => "修改版與版權",

        ("Based on Smooth 0.6.0 by fursonek", "vi") => "Dựa trên Smooth 0.6.0 của fursonek",
        ("Based on Smooth 0.6.0 by fursonek", "cs") => "Založeno na Smooth 0.6.0 od fursonek",
        ("Based on Smooth 0.6.0 by fursonek", "de") => "Basiert auf Smooth 0.6.0 von fursonek",
        ("Based on Smooth 0.6.0 by fursonek", "es") => "Basado en Smooth 0.6.0 de fursonek",
        ("Based on Smooth 0.6.0 by fursonek", "fr") => "Basé sur Smooth 0.6.0 par fursonek",
        ("Based on Smooth 0.6.0 by fursonek", "hu") => "A fursonek-féle Smooth 0.6.0 alapján",
        ("Based on Smooth 0.6.0 by fursonek", "it") => "Basato su Smooth 0.6.0 di fursonek",
        ("Based on Smooth 0.6.0 by fursonek", "ja") => "fursonek 作 Smooth 0.6.0 をベースに作成",
        ("Based on Smooth 0.6.0 by fursonek", "ko") => "fursonek의 Smooth 0.6.0 기반",
        ("Based on Smooth 0.6.0 by fursonek", "pl") => "Na podstawie Smooth 0.6.0 autorstwa fursonek",
        ("Based on Smooth 0.6.0 by fursonek", "pt") => "Baseado no Smooth 0.6.0 de fursonek",
        ("Based on Smooth 0.6.0 by fursonek", "ru") => "На основе Smooth 0.6.0 от fursonek",
        ("Based on Smooth 0.6.0 by fursonek", "tr") => "fursonek tarafından geliştirilen Smooth 0.6.0 tabanlı",
        ("Based on Smooth 0.6.0 by fursonek", "zh-cn") => "基于 fursonek 的 Smooth 0.6.0",
        ("Based on Smooth 0.6.0 by fursonek", "zh-tw") => "基於 fursonek 的 Smooth 0.6.0",

        ("Original open-source project", "vi") => "Dự án mã nguồn mở gốc",
        ("Original open-source project", "cs") => "Původní open-source projekt",
        ("Original open-source project", "de") => "Ursprüngliches Open-Source-Projekt",
        ("Original open-source project", "es") => "Proyecto original de código abierto",
        ("Original open-source project", "fr") => "Projet open source d’origine",
        ("Original open-source project", "hu") => "Eredeti nyílt forráskódú projekt",
        ("Original open-source project", "it") => "Progetto open source originale",
        ("Original open-source project", "ja") => "オリジナルのオープンソースプロジェクト",
        ("Original open-source project", "ko") => "원본 오픈소스 프로젝트",
        ("Original open-source project", "pl") => "Oryginalny projekt open source",
        ("Original open-source project", "pt") => "Projeto original de código aberto",
        ("Original open-source project", "ru") => "Исходный проект с открытым исходным кодом",
        ("Original open-source project", "tr") => "Orijinal açık kaynaklı proje",
        ("Original open-source project", "zh-cn") => "原始开源项目",
        ("Original open-source project", "zh-tw") => "原始開源專案",

        ("Modified by tuannghiak49-byte", "vi") => "Tùy chỉnh bởi tuannghiak49-byte",
        ("Modified by tuannghiak49-byte", "cs") => "Upravil tuannghiak49-byte",
        ("Modified by tuannghiak49-byte", "de") => "Modifiziert von tuannghiak49-byte",
        ("Modified by tuannghiak49-byte", "es") => "Modificado por tuannghiak49-byte",
        ("Modified by tuannghiak49-byte", "fr") => "Modifié par tuannghiak49-byte",
        ("Modified by tuannghiak49-byte", "hu") => "Módosította: tuannghiak49-byte",
        ("Modified by tuannghiak49-byte", "it") => "Modificato da tuannghiak49-byte",
        ("Modified by tuannghiak49-byte", "ja") => "tuannghiak49-byte によるカスタム版",
        ("Modified by tuannghiak49-byte", "ko") => "tuannghiak49-byte 수정",
        ("Modified by tuannghiak49-byte", "pl") => "Zmodyfikowane przez tuannghiak49-byte",
        ("Modified by tuannghiak49-byte", "pt") => "Modificado por tuannghiak49-byte",
        ("Modified by tuannghiak49-byte", "ru") => "Модификация от tuannghiak49-byte",
        ("Modified by tuannghiak49-byte", "tr") => "tuannghiak49-byte tarafından düzenlendi",
        ("Modified by tuannghiak49-byte", "zh-cn") => "由 tuannghiak49-byte 修改",
        ("Modified by tuannghiak49-byte", "zh-tw") => "由 tuannghiak49-byte 修改",

        ("Custom fork with UI tweaks and updates", "vi") => "Bản mod với tinh chỉnh giao diện và cập nhật riêng",
        ("Custom fork with UI tweaks and updates", "cs") => "Vlastní fork s úpravami rozhraní a aktualizacemi",
        ("Custom fork with UI tweaks and updates", "de") => "Eigener Fork mit UI-Anpassungen und Updates",
        ("Custom fork with UI tweaks and updates", "es") => "Fork personalizado con mejoras visuales y actualizaciones",
        ("Custom fork with UI tweaks and updates", "fr") => "Fork personnalisé avec améliorations et mises à jour",
        ("Custom fork with UI tweaks and updates", "hu") => "Egyedi fork felületi javításokkal és frissítésekkel",
        ("Custom fork with UI tweaks and updates", "it") => "Fork personalizzato con miglioramenti e aggiornamenti",
        ("Custom fork with UI tweaks and updates", "ja") => "UI 調整と独自アップデートを備えたフォーク",
        ("Custom fork with UI tweaks and updates", "ko") => "UI 개선 및 자체 업데이트를 포함한 포크",
        ("Custom fork with UI tweaks and updates", "pl") => "Własny fork z poprawkami interfejsu i aktualizacjami",
        ("Custom fork with UI tweaks and updates", "pt") => "Fork personalizado com melhorias de interface e atualizações",
        ("Custom fork with UI tweaks and updates", "ru") => "Форк с доработками интерфейса и обновлениями",
        ("Custom fork with UI tweaks and updates", "tr") => "Arayüz iyileştirmeleri ve güncellemeler içeren çatal",
        ("Custom fork with UI tweaks and updates", "zh-cn") => "包含界面优化与独立更新的衍生版",
        ("Custom fork with UI tweaks and updates", "zh-tw") => "包含介面優化與獨立更新的衍生版",

        ("Shadow", "vi") => "Đổ bóng",
        ("Shadow", "cs") => "Stín",
        ("Shadow", "de") => "Schatten",
        ("Shadow", "es") => "Sombra",
        ("Shadow", "fr") => "Ombre",
        ("Shadow", "hu") => "Árnyék",
        ("Shadow", "it") => "Ombra",
        ("Shadow", "ja") => "影",
        ("Shadow", "ko") => "그림자",
        ("Shadow", "pl") => "Cień",
        ("Shadow", "pt") => "Sombra",
        ("Shadow", "ru") => "Тень",
        ("Shadow", "tr") => "Gölge",
        ("Shadow", "zh-cn") => "阴影",
        ("Shadow", "zh-tw") => "陰影",

        ("How strong the drop shadow is", "vi") => "Độ đậm của bóng dưới thanh và bảng",
        ("How strong the drop shadow is", "cs") => "Jak výrazný je stín pod panelem a okny",
        ("How strong the drop shadow is", "de") => "Wie stark der Schatten unter Leiste und Fenstern ist",
        ("How strong the drop shadow is", "es") => "Intensidad de la sombra bajo la barra y los paneles",
        ("How strong the drop shadow is", "fr") => "Intensité de l’ombre sous la barre et les panneaux",
        ("How strong the drop shadow is", "hu") => "A sáv és a panelek alatti árnyék erőssége",
        ("How strong the drop shadow is", "it") => "Intensità dell’ombra sotto la barra e i pannelli",
        ("How strong the drop shadow is", "ja") => "バーやパネルの影の濃さ",
        ("How strong the drop shadow is", "ko") => "바와 패널 아래 그림자의 강도",
        ("How strong the drop shadow is", "pl") => "Jak mocny jest cień pod paskiem i panelami",
        ("How strong the drop shadow is", "pt") => "Intensidade da sombra sob a barra e os painéis",
        ("How strong the drop shadow is", "ru") => "Насыщенность тени под панелью и окнами",
        ("How strong the drop shadow is", "tr") => "Çubuk ve panellerin altındaki gölge yoğunluğu",
        ("How strong the drop shadow is", "zh-cn") => "任务栏和面板下方阴影的深浅",
        ("How strong the drop shadow is", "zh-tw") => "工作列與面板下方陰影的深淺",

        ("Device battery", "vi") => "Pin thiết bị",
        ("Device battery", "cs") => "Baterie zařízení",
        ("Device battery", "de") => "Geräteakku",
        ("Device battery", "es") => "Batería de dispositivos",
        ("Device battery", "fr") => "Batterie des appareils",
        ("Device battery", "hu") => "Eszközök akkumulátora",
        ("Device battery", "it") => "Batteria dispositivi",
        ("Device battery", "ja") => "デバイスのバッテリー",
        ("Device battery", "ko") => "장치 배터리",
        ("Device battery", "pl") => "Bateria urządzeń",
        ("Device battery", "pt") => "Bateria de dispositivos",
        ("Device battery", "ru") => "Заряд устройств",
        ("Device battery", "tr") => "Cihaz pili",
        ("Device battery", "zh-cn") => "外设电量",
        ("Device battery", "zh-tw") => "裝置電量",

        ("No wireless devices connected", "vi") => "Chưa có thiết bị không dây nào kết nối",
        ("No wireless devices connected", "cs") => "Žádná připojená bezdrátová zařízení",
        ("No wireless devices connected", "de") => "Keine drahtlosen Geräte verbunden",
        ("No wireless devices connected", "es") => "No hay dispositivos inalámbricos conectados",
        ("No wireless devices connected", "fr") => "Aucun appareil sans fil connecté",
        ("No wireless devices connected", "hu") => "Nincs csatlakoztatott vezeték nélküli eszköz",
        ("No wireless devices connected", "it") => "Nessun dispositivo wireless connesso",
        ("No wireless devices connected", "ja") => "接続中のワイヤレスデバイスはありません",
        ("No wireless devices connected", "ko") => "연결된 무선 장치가 없습니다",
        ("No wireless devices connected", "pl") => "Brak połączonych urządzeń bezprzewodowych",
        ("No wireless devices connected", "pt") => "Nenhum dispositivo sem fio conectado",
        ("No wireless devices connected", "ru") => "Нет подключённых беспроводных устройств",
        ("No wireless devices connected", "tr") => "Bağlı kablosuz cihaz yok",
        ("No wireless devices connected", "zh-cn") => "未连接无线设备",
        ("No wireless devices connected", "zh-tw") => "未連接無線裝置",

        ("Battery not reported", "vi") => "Chưa rõ mức pin",
        ("Battery not reported", "cs") => "Stav baterie nedostupný",
        ("Battery not reported", "de") => "Akkustand nicht gemeldet",
        ("Battery not reported", "es") => "Batería no informada",
        ("Battery not reported", "fr") => "Niveau de batterie inconnu",
        ("Battery not reported", "hu") => "Akkuszint nem elérhető",
        ("Battery not reported", "it") => "Livello batteria non disponibile",
        ("Battery not reported", "ja") => "バッテリー残量不明",
        ("Battery not reported", "ko") => "배터리 정보 없음",
        ("Battery not reported", "pl") => "Brak danych o baterii",
        ("Battery not reported", "pt") => "Bateria não informada",
        ("Battery not reported", "ru") => "Уровень заряда неизвестен",
        ("Battery not reported", "tr") => "Pil durumu bilinmiyor",
        ("Battery not reported", "zh-cn") => "未报告电量",
        ("Battery not reported", "zh-tw") => "未回報電量",

        ("Low battery", "vi") => "Pin yếu",
        ("Low battery", "cs") => "Slabá baterie",
        ("Low battery", "de") => "Akku schwach",
        ("Low battery", "es") => "Batería baja",
        ("Low battery", "fr") => "Batterie faible",
        ("Low battery", "hu") => "Alacsony töltöttség",
        ("Low battery", "it") => "Batteria scarica",
        ("Low battery", "ja") => "バッテリー残量低下",
        ("Low battery", "ko") => "배터리 부족",
        ("Low battery", "pl") => "Słaba bateria",
        ("Low battery", "pt") => "Bateria fraca",
        ("Low battery", "ru") => "Низкий заряд",
        ("Low battery", "tr") => "Düşük pil",
        ("Low battery", "zh-cn") => "电量低",
        ("Low battery", "zh-tw") => "電量低",

        ("Headphones", "vi") => "Tai nghe",
        ("Headphones", "cs") => "Sluchátka",
        ("Headphones", "de") => "Kopfhörer",
        ("Headphones", "es") => "Auriculares",
        ("Headphones", "fr") => "Casque / Écouteurs",
        ("Headphones", "hu") => "Fejhallgató",
        ("Headphones", "it") => "Cuffie",
        ("Headphones", "ja") => "ヘッドホン",
        ("Headphones", "ko") => "헤드폰",
        ("Headphones", "pl") => "Słuchawki",
        ("Headphones", "pt") => "Fones de ouvido",
        ("Headphones", "ru") => "Наушники",
        ("Headphones", "tr") => "Kulaklık",
        ("Headphones", "zh-cn") => "耳机",
        ("Headphones", "zh-tw") => "耳機",

        ("Speaker", "vi") => "Loa",
        ("Speaker", "cs") => "Reproduktor",
        ("Speaker", "de") => "Lautsprecher",
        ("Speaker", "es") => "Altavoz",
        ("Speaker", "fr") => "Haut-parleur",
        ("Speaker", "hu") => "Hangszóró",
        ("Speaker", "it") => "Altoparlante",
        ("Speaker", "ja") => "スピーカー",
        ("Speaker", "ko") => "스피커",
        ("Speaker", "pl") => "Głośnik",
        ("Speaker", "pt") => "Alto-falante",
        ("Speaker", "ru") => "Колонка",
        ("Speaker", "tr") => "Hoparlör",
        ("Speaker", "zh-cn") => "扬声器",
        ("Speaker", "zh-tw") => "喇叭",

        ("Mouse", "vi") => "Chuột",
        ("Mouse", "cs") => "Myš",
        ("Mouse", "de") => "Maus",
        ("Mouse", "es") => "Ratón",
        ("Mouse", "fr") => "Souris",
        ("Mouse", "hu") => "Egér",
        ("Mouse", "it") => "Mouse",
        ("Mouse", "ja") => "マウス",
        ("Mouse", "ko") => "마우스",
        ("Mouse", "pl") => "Mysz",
        ("Mouse", "pt") => "Mouse",
        ("Mouse", "ru") => "Мышь",
        ("Mouse", "tr") => "Fare",
        ("Mouse", "zh-cn") => "鼠标",
        ("Mouse", "zh-tw") => "滑鼠",

        ("Keyboard", "vi") => "Bàn phím",
        ("Keyboard", "cs") => "Klávesnice",
        ("Keyboard", "de") => "Tastatur",
        ("Keyboard", "es") => "Teclado",
        ("Keyboard", "fr") => "Clavier",
        ("Keyboard", "hu") => "Billentyűzet",
        ("Keyboard", "it") => "Tastiera",
        ("Keyboard", "ja") => "キーボード",
        ("Keyboard", "ko") => "키보드",
        ("Keyboard", "pl") => "Klawiatura",
        ("Keyboard", "pt") => "Teclado",
        ("Keyboard", "ru") => "Клавиатура",
        ("Keyboard", "tr") => "Klavye",
        ("Keyboard", "zh-cn") => "键盘",
        ("Keyboard", "zh-tw") => "鍵盤",

        ("Gamepad", "vi") => "Tay cầm",
        ("Gamepad", "cs") => "Herní ovladač",
        ("Gamepad", "de") => "Gamepad",
        ("Gamepad", "es") => "Mando",
        ("Gamepad", "fr") => "Manette",
        ("Gamepad", "hu") => "Kontroller",
        ("Gamepad", "it") => "Controller",
        ("Gamepad", "ja") => "ゲームパッド",
        ("Gamepad", "ko") => "게임패드",
        ("Gamepad", "pl") => "Kontroler",
        ("Gamepad", "pt") => "Controle",
        ("Gamepad", "ru") => "Геймпад",
        ("Gamepad", "tr") => "Oyun kumandası",
        ("Gamepad", "zh-cn") => "游戏手柄",
        ("Gamepad", "zh-tw") => "遊戲手把",

        ("Wireless device", "vi") => "Thiết bị không dây",
        ("Wireless device", "cs") => "Bezdrátové zařízení",
        ("Wireless device", "de") => "Drahtloses Gerät",
        ("Wireless device", "es") => "Dispositivo inalámbrico",
        ("Wireless device", "fr") => "Appareil sans fil",
        ("Wireless device", "hu") => "Vezeték nélküli eszköz",
        ("Wireless device", "it") => "Dispositivo wireless",
        ("Wireless device", "ja") => "ワイヤレスデバイス",
        ("Wireless device", "ko") => "무선 장치",
        ("Wireless device", "pl") => "Urządzenie bezprzewodowe",
        ("Wireless device", "pt") => "Dispositivo sem fio",
        ("Wireless device", "ru") => "Беспроводное устройство",
        ("Wireless device", "tr") => "Kablosuz cihaz",
        ("Wireless device", "zh-cn") => "无线设备",
        ("Wireless device", "zh-tw") => "無線裝置",

        ("Date format", "vi") => "Định dạng ngày",
        ("Date format", "cs") => "Formát data",
        ("Date format", "de") => "Datumsformat",
        ("Date format", "es") => "Formato de fecha",
        ("Date format", "fr") => "Format de date",
        ("Date format", "hu") => "Dátumformátum",
        ("Date format", "it") => "Formato data",
        ("Date format", "ja") => "日付の形式",
        ("Date format", "ko") => "날짜 형식",
        ("Date format", "pl") => "Format daty",
        ("Date format", "pt") => "Formato de data",
        ("Date format", "ru") => "Формат даты",
        ("Date format", "tr") => "Tarih biçimi",
        ("Date format", "zh-cn") => "日期格式",
        ("Date format", "zh-tw") => "日期格式",

        ("Short", "vi") => "Gọn",
        ("Short", "cs") => "Krátký",
        ("Short", "de") => "Kurz",
        ("Short", "es") => "Corto",
        ("Short", "fr") => "Court",
        ("Short", "hu") => "Rövid",
        ("Short", "it") => "Breve",
        ("Short", "ja") => "簡略",
        ("Short", "ko") => "간단히",
        ("Short", "pl") => "Krótki",
        ("Short", "pt") => "Curto",
        ("Short", "ru") => "Краткий",
        ("Short", "tr") => "Kısa",
        ("Short", "zh-cn") => "精简",
        ("Short", "zh-tw") => "精簡",

        ("Full", "vi") => "Đầy đủ",
        ("Full", "cs") => "Celý",
        ("Full", "de") => "Voll",
        ("Full", "es") => "Completo",
        ("Full", "fr") => "Complet",
        ("Full", "hu") => "Teljes",
        ("Full", "it") => "Completo",
        ("Full", "ja") => "完全",
        ("Full", "ko") => "전체",
        ("Full", "pl") => "Pełny",
        ("Full", "pt") => "Completo",
        ("Full", "ru") => "Полный",
        ("Full", "tr") => "Tam",
        ("Full", "zh-cn") => "完整",
        ("Full", "zh-tw") => "完整",

        ("Glass style", "vi") => "Chất liệu kính",
        ("Glass style", "cs") => "Styl skla",
        ("Glass style", "de") => "Glasstil",
        ("Glass style", "es") => "Estilo de cristal",
        ("Glass style", "fr") => "Style du verre",
        ("Glass style", "hu") => "Üveg stílusa",
        ("Glass style", "it") => "Stile del vetro",
        ("Glass style", "ja") => "ガラスの質感",
        ("Glass style", "ko") => "유리 스타일",
        ("Glass style", "pl") => "Styl szkła",
        ("Glass style", "pt") => "Estilo do vidro",
        ("Glass style", "ru") => "Стиль стекла",
        ("Glass style", "tr") => "Cam stili",
        ("Glass style", "zh-cn") => "玻璃质感",
        ("Glass style", "zh-tw") => "玻璃質感",

        ("Transparency, refractive edge and specular highlight", "vi") => "Độ trong, viền khúc xạ và ánh sáng phản quang",
        ("Transparency, refractive edge and specular highlight", "cs") => "Průhlednost, lom na hraně a odlesk světla",
        ("Transparency, refractive edge and specular highlight", "de") => "Transparenz, Lichtkante und Spiegelglanz",
        ("Transparency, refractive edge and specular highlight", "es") => "Transparencia, borde refractivo y brillo especular",
        ("Transparency, refractive edge and specular highlight", "fr") => "Transparence, bord réfractif et reflet lumineux",
        ("Transparency, refractive edge and specular highlight", "hu") => "Átlátszóság, fénytörő él és csillogás",
        ("Transparency, refractive edge and specular highlight", "it") => "Trasparenza, bordo rifrattivo e riflesso",
        ("Transparency, refractive edge and specular highlight", "ja") => "透明度、屈折エッジ、光沢ハイライト",
        ("Transparency, refractive edge and specular highlight", "ko") => "투명도, 굴절 테두리 및 반사 하이라이트",
        ("Transparency, refractive edge and specular highlight", "pl") => "Przezroczystość, załamanie krawędzi i połysk",
        ("Transparency, refractive edge and specular highlight", "pt") => "Transparência, borda refrativa e brilho especular",
        ("Transparency, refractive edge and specular highlight", "ru") => "Прозрачность, световая кромка и блик",
        ("Transparency, refractive edge and specular highlight", "tr") => "Saydamlık, kırılma kenarı ve ışık parlaması",
        ("Transparency, refractive edge and specular highlight", "zh-cn") => "通透度、折射边缘与高光反射",
        ("Transparency, refractive edge and specular highlight", "zh-tw") => "通透度、折射邊緣與高光反射",

        ("Liquid", "vi") => "Kính lỏng",
        ("Liquid", "cs") => "Tekuté",
        ("Liquid", "de") => "Flüssig",
        ("Liquid", "es") => "Líquido",
        ("Liquid", "fr") => "Liquide",
        ("Liquid", "hu") => "Folyékony",
        ("Liquid", "it") => "Liquido",
        ("Liquid", "ja") => "リキッド",
        ("Liquid", "ko") => "리퀴드",
        ("Liquid", "pl") => "Płynne",
        ("Liquid", "pt") => "Líquido",
        ("Liquid", "ru") => "Жидкое",
        ("Liquid", "tr") => "Sıvı",
        ("Liquid", "zh-cn") => "液态玻璃",
        ("Liquid", "zh-tw") => "液態玻璃",

        ("Frosted", "vi") => "Kính mờ",
        ("Frosted", "cs") => "Matné",
        ("Frosted", "de") => "Mattiert",
        ("Frosted", "es") => "Esmerilado",
        ("Frosted", "fr") => "Dépoli",
        ("Frosted", "hu") => "Matt",
        ("Frosted", "it") => "Satinato",
        ("Frosted", "ja") => "すりガラス",
        ("Frosted", "ko") => "불투명",
        ("Frosted", "pl") => "Matowe",
        ("Frosted", "pt") => "Fosco",
        ("Frosted", "ru") => "Матовое",
        ("Frosted", "tr") => "Buzlu",
        ("Frosted", "zh-cn") => "磨砂",
        ("Frosted", "zh-tw") => "霧面",

        ("Classic", "vi") => "Cổ điển",
        ("Classic", "cs") => "Klasické",
        ("Classic", "de") => "Klassisch",
        ("Classic", "es") => "Clásico",
        ("Classic", "fr") => "Classique",
        ("Classic", "hu") => "Klasszikus",
        ("Classic", "it") => "Classico",
        ("Classic", "ja") => "クラシック",
        ("Classic", "ko") => "클래식",
        ("Classic", "pl") => "Klasyczne",
        ("Classic", "pt") => "Clássico",
        ("Classic", "ru") => "Классика",
        ("Classic", "tr") => "Klasik",
        ("Classic", "zh-cn") => "经典",
        ("Classic", "zh-tw") => "經典",

        ("Specular", "vi") => "Phản quang",
        ("Specular", "cs") => "Odlesk",
        ("Specular", "de") => "Glanz",
        ("Specular", "es") => "Brillo",
        ("Specular", "fr") => "Reflet",
        ("Specular", "hu") => "Csillogás",
        ("Specular", "it") => "Riflesso",
        ("Specular", "ja") => "光沢",
        ("Specular", "ko") => "반사광",
        ("Specular", "pl") => "Połysk",
        ("Specular", "pt") => "Brilho",
        ("Specular", "ru") => "Блик",
        ("Specular", "tr") => "Parlama",
        ("Specular", "zh-cn") => "高光",
        ("Specular", "zh-tw") => "高光",

        ("How bright the glass highlight and edge are", "vi") => "Độ sáng của vệt phản quang và viền kính",
        ("How bright the glass highlight and edge are", "cs") => "Jak jasný je odlesk a okraj skla",
        ("How bright the glass highlight and edge are", "de") => "Wie hell der Glanz und die Glaskante sind",
        ("How bright the glass highlight and edge are", "es") => "Intensidad del reflejo y del borde del cristal",
        ("How bright the glass highlight and edge are", "fr") => "Intensité du reflet et du bord du verre",
        ("How bright the glass highlight and edge are", "hu") => "A csillogás és az üveg szélének fényereje",
        ("How bright the glass highlight and edge are", "it") => "Luminosità del riflesso e del bordo del vetro",
        ("How bright the glass highlight and edge are", "ja") => "ガラスのハイライトと縁の明るさ",
        ("How bright the glass highlight and edge are", "ko") => "유리 하이라이트와 테두리의 밝기",
        ("How bright the glass highlight and edge are", "pl") => "Jak jasny jest połysk i krawędź szkła",
        ("How bright the glass highlight and edge are", "pt") => "Intensidade do reflexo e da borda do vidro",
        ("How bright the glass highlight and edge are", "ru") => "Яркость блика и кромки стекла",
        ("How bright the glass highlight and edge are", "tr") => "Cam parlaması ve kenar ışığının yoğunluğu",
        ("How bright the glass highlight and edge are", "zh-cn") => "玻璃高光与边缘亮线的强度",
        ("How bright the glass highlight and edge are", "zh-tw") => "玻璃高光與邊緣亮線的強度",

        ("Incoming calls", "vi") => "Cuộc gọi đến",
        ("Incoming calls", "cs") => "Příchozí hovory",
        ("Incoming calls", "de") => "Eingehende Anrufe",
        ("Incoming calls", "es") => "Llamadas entrantes",
        ("Incoming calls", "fr") => "Appels entrants",
        ("Incoming calls", "hu") => "Bejövő hívások",
        ("Incoming calls", "it") => "Chiamate in arrivo",
        ("Incoming calls", "ja") => "着信通知",
        ("Incoming calls", "ko") => "수신 전화",
        ("Incoming calls", "pl") => "Połączenia przychodzące",
        ("Incoming calls", "pt") => "Chamadas recebidas",
        ("Incoming calls", "ru") => "Входящие вызовы",
        ("Incoming calls", "tr") => "Gelen aramalar",
        ("Incoming calls", "zh-cn") => "来电提醒",
        ("Incoming calls", "zh-tw") => "來電提醒",

        ("Show calls from Zalo, Messenger and other apps in the pill", "vi") => "Hiện cuộc gọi từ Zalo, Messenger và ứng dụng khác trên đảo chính",
        ("Show calls from Zalo, Messenger and other apps in the pill", "cs") => "Zobrazí hovory ze Zalo, Messengeru a dalších aplikací v pilulce",
        ("Show calls from Zalo, Messenger and other apps in the pill", "de") => "Zeigt Anrufe von Zalo, Messenger und anderen Apps in der Pille",
        ("Show calls from Zalo, Messenger and other apps in the pill", "es") => "Muestra llamadas de Zalo, Messenger y otras apps en la píldora",
        ("Show calls from Zalo, Messenger and other apps in the pill", "fr") => "Affiche les appels de Zalo, Messenger et d’autres applis dans la pilule",
        ("Show calls from Zalo, Messenger and other apps in the pill", "hu") => "A Zalo, a Messenger és más alkalmazások hívásai a kapszulában",
        ("Show calls from Zalo, Messenger and other apps in the pill", "it") => "Mostra nella pillola le chiamate da Zalo, Messenger e altre app",
        ("Show calls from Zalo, Messenger and other apps in the pill", "ja") => "Zalo や Messenger などの着信をピルに表示します",
        ("Show calls from Zalo, Messenger and other apps in the pill", "ko") => "Zalo, Messenger 및 기타 앱의 전화를 알약에 표시합니다",
        ("Show calls from Zalo, Messenger and other apps in the pill", "pl") => "Pokazuje połączenia z Zalo, Messengera i innych aplikacji w pigułce",
        ("Show calls from Zalo, Messenger and other apps in the pill", "pt") => "Mostra chamadas do Zalo, Messenger e outros apps na pílula",
        ("Show calls from Zalo, Messenger and other apps in the pill", "ru") => "Показывает звонки из Zalo, Messenger и других приложений в пилюле",
        ("Show calls from Zalo, Messenger and other apps in the pill", "tr") => "Zalo, Messenger ve diğer uygulamalardan gelen aramaları hapta gösterir",
        ("Show calls from Zalo, Messenger and other apps in the pill", "zh-cn") => "在主岛显示来自 Zalo、Messenger 和其他应用的来电",
        ("Show calls from Zalo, Messenger and other apps in the pill", "zh-tw") => "在主島顯示來自 Zalo、Messenger 與其他應用的來電",

        ("Incoming call", "vi") => "Cuộc gọi đến",
        ("Incoming call", "cs") => "Příchozí hovor",
        ("Incoming call", "de") => "Eingehender Anruf",
        ("Incoming call", "es") => "Llamada entrante",
        ("Incoming call", "fr") => "Appel entrant",
        ("Incoming call", "hu") => "Bejövő hívás",
        ("Incoming call", "it") => "Chiamata in arrivo",
        ("Incoming call", "ja") => "着信中",
        ("Incoming call", "ko") => "수신 전화",
        ("Incoming call", "pl") => "Połączenie przychodzące",
        ("Incoming call", "pt") => "Chamada recebida",
        ("Incoming call", "ru") => "Входящий вызов",
        ("Incoming call", "tr") => "Gelen arama",
        ("Incoming call", "zh-cn") => "来电",
        ("Incoming call", "zh-tw") => "來電",

        _ => en,
    }
}
/// Whether every language other than English has this text.
pub fn known(en: &str) -> bool {
    LOCALES.iter().skip(1).all(|l| l.texts().one.contains_key(en))
}

/// What to understand: English, the language in use, and those the user has a keyboard for.
pub fn words() -> Vec<&'static Words> {
    let (now, typed) = (LANGUAGE.load(Ordering::Relaxed), TYPED.load(Ordering::Relaxed));
    LOCALES.iter().enumerate().filter(|(i, _)| *i == SOURCE || *i == now || typed >> i & 1 == 1).map(|(_, l)| l.words()).collect()
}
/// `1 file`, `2 files`: the forms of the language are under `one|many` in its file, English is used without them.
pub fn plural(n: u64, one: &str, many: &str) -> String {
    let c = current();
    let form = c.texts().forms.get(format!("{one}|{many}").as_str()).and_then(|f| f.get(c.head().rule.form(n)).copied());
    match form.unwrap_or(if n == 1 { one } else { many }) {
        f if f.contains("{}") => f.replace("{}", &n.to_string()),
        f => format!("{n} {f}"),
    }
}

/// `50%`, or `%50` in Turkish.
pub fn percent(n: impl std::fmt::Display) -> String {
    current().head().percent.replace("{}", &n.to_string())
}

/// A name from the list of the language, or from English where it has none.
fn name(of: fn(&Head) -> &Vec<&'static str>, i: usize) -> &'static str {
    of(current().head()).get(i).or_else(|| of(LOCALES[SOURCE].head()).get(i)).copied().unwrap_or_default()
}
pub fn weekday(w: usize) -> &'static str {
    name(|c| &c.days, w % 7)
}
pub fn weekday_short(w: usize) -> &'static str {
    name(|c| &c.days_short, w % 7)
}
pub fn month(m: u8) -> &'static str {
    name(|c| &c.months_nominative, (m.max(1) as usize - 1) % 12)
}
/// `December 2026`.
pub fn month_year(d: crate::date::Date) -> String {
    current().head().month_year.replace("{month}", month(d.m)).replace("{year}", &d.y.to_string())
}
/// Polish names of days are written small, but not at the beginning of a line.
pub fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}
/// `Thursday, December 24` / `czwartek, 24 grudnia`.
pub fn long_date(d: crate::date::Date) -> String {
    let month = name(|c| &c.months, (d.m.max(1) as usize - 1) % 12);
    current().head().long_date.replace("{weekday}", weekday(d.weekday())).replace("{day}", &d.d.to_string()).replace("{month}", month)
}

pub fn span(secs: i64) -> String {
    duration_units(crate::date::span(secs))
}
pub fn exact(secs: i64) -> String {
    duration_units(crate::date::exact(secs))
}
fn duration_units(s: String) -> String {
    let units = &current().head().units;
    s.chars().map(|c| ["d", "h", "m", "s"].iter().position(|u| u.starts_with(c)).and_then(|i| units.get(i)).map_or(c.to_string(), |u| u.to_string())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    // The language is one for the whole program, so the tests that change it take turns.
    fn alone() -> std::sync::MutexGuard<'static, ()> {
        static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        LOCK.lock().unwrap_or_else(|e| e.into_inner())
    }

    #[test]
    fn plurals_and_dates() {
        let _g = alone();
        let f = |n| plural(n, "window", "windows");
        set_language("en");
        assert_eq!((f(1), f(2)), ("1 window".into(), "2 windows".into()));
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "Thursday, December 24");
        assert_eq!(tr("Settings"), "Settings");
        assert_eq!((weekday_short(0), weekday_short(7), month(12)), ("Mon", "Mon", "December"));
        assert_eq!(language_code(), "en");
        assert!(!decimal_comma());
        assert_eq!(exact(90), "1m 30s");

        set_language("pl");
        assert_eq!((0..7).map(|d| capital(weekday(d))).collect::<String>(), "PoniedziałekWtorekŚrodaCzwartekPiątekSobotaNiedziela");
        assert_eq!([f(1), f(3), f(5), f(12), f(22)], ["1 okno", "3 okna", "5 okien", "12 okien", "22 okna"].map(String::from));
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "czwartek, 24 grudnia");
        assert_eq!(tr("Settings"), "Ustawienia");
        assert_eq!(language_code(), "pl");
        assert!(decimal_comma());
        assert_eq!(exact(90), "1m 30s");

        set_language("ru");
        assert_eq!(tr("Settings"), "Настройки");
        assert_eq!(tr("A missing translation"), "A missing translation");
        assert_eq!(language_code(), "ru");
        assert!(decimal_comma());
        assert_eq!(capital(weekday(3)), "Четверг");
        assert_eq!((weekday_short(0), weekday_short(6), weekday_short(7)), ("пн", "вс", "пн"));
        assert_eq!((month(1), month(12)), ("Январь", "Декабрь"));
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "четверг, 24 декабря");
        assert_eq!(long_date(crate::date::Date::new(2026, 1, 1)), "четверг, 1 января");
        assert_eq!(
            [f(0), f(1), f(2), f(5), f(11), f(12), f(14), f(21), f(22), f(101), f(111)],
            ["0 окон", "1 окно", "2 окна", "5 окон", "11 окон", "12 окон", "14 окон", "21 окно", "22 окна", "101 окно", "111 окон"].map(String::from)
        );
        assert_eq!(plural(2, "agent at work", "agents at work"), "2 агента работают");
        assert_eq!(plural(5, "account with limits", "accounts with limits"), "5 аккаунтов с лимитами");
        assert_eq!(plural(3, "a thing", "things"), "3 things");
        assert_eq!((span(4 * 3600 + 13 * 60), exact(90)), ("4ч 13м".into(), "1м 30с".into()));

        set_language("vi");
        assert_eq!(local("Device battery"), "Pin thiết bị");
        assert_eq!(local("Based on Smooth 0.6.0 by fursonek"), "Dựa trên Smooth 0.6.0 của fursonek");
        set_language("klingon");
        assert_eq!(language_code(), "en");
        assert_eq!(local("Device battery"), "Device battery");
    }
    #[test]
    fn the_system_language_and_the_choice() {
        assert_eq!(["ru-RU", "pl", "PL_pl", "en-US", "plt-MG", ""].map(detect), ["ru", "pl", "pl", "en", "en", "en"]);
        assert_eq!([resolve("auto", "pl"), resolve("ru", "pl"), resolve("klingon", "pl"), resolve("klingon", "klingon"), resolve("en", "pl")], ["pl", "ru", "pl", "en", "en"]);
    }
    #[test]
    fn every_name_of_a_language_in_windows() {
        let some = [
            ("zh-CN", "zh-cn"),
            ("zh-Hans-SG", "zh-cn"),
            ("zh-TW", "zh-tw"),
            ("zh-HK", "zh-tw"),
            ("zh-Hant-MO", "zh-tw"),
            ("pt-BR", "pt"),
            ("pt-PT", "pt"),
            ("es-MX", "es"),
            ("de-AT", "de"),
            ("ja-JP", "ja"),
            ("sv-SE", "en"),
        ];
        for (name, code) in some {
            assert_eq!(detect(name), code, "{name}");
        }
    }
    #[test]
    fn numbers_and_dates_of_other_languages() {
        let _g = alone();
        let d = crate::date::Date::new(2026, 12, 24);
        let all = [
            ("cs", "čtvrtek 24. prosince", "Prosinec 2026", "5 oken"),
            ("de", "Donnerstag, 24. Dezember", "Dezember 2026", "5 Fenster"),
            ("es", "jueves, 24 de diciembre", "Diciembre de 2026", "5 ventanas"),
            ("hu", "december 24., csütörtök", "2026. december", "5 ablak"),
            ("vi", "Thứ Năm, 24 tháng 12", "Tháng 12, 2026", "5 cửa sổ"),
            ("ja", "12月24日 木曜日", "2026年12月", "5 個のウィンドウ"),
            ("ko", "12월 24일 목요일", "2026년 12월", "창 5개"),
            ("zh-cn", "12月24日 星期四", "2026年12月", "5 个窗口"),
        ];
        for (code, day, month, windows) in all {
            set_language(code);
            assert_eq!([long_date(d), month_year(d), plural(5, "window", "windows")], [day, month, windows].map(String::from), "{code}");
        }
        set_language("tr");
        assert_eq!((percent(50), exact(90)), ("%50".into(), "1dk 30sn".into()));
        set_language("fr");
        assert_eq!([plural(0, "day", "days"), plural(1, "day", "days"), plural(2, "day", "days")], ["0 jour", "1 jour", "2 jours"].map(String::from));
        set_language("en");
    }
    #[test]
    fn catalogs_are_whole() {
        assert_eq!(LOCALES[SOURCE].code, "en");
        assert!(LOCALES[SOURCE].texts().one.is_empty());
        let codes: HashSet<_> = LOCALES.iter().map(|l| l.code).collect();
        assert_eq!(codes.len(), LOCALES.len(), "a code is used twice");
        let mut tags = HashSet::new();
        for l in &LOCALES {
            let c = l.head();
            assert!(!c.name.is_empty(), "{}: no name", l.code);
            assert!(c.tags.iter().all(|t| tags.insert(t)), "{}: a tag is used twice", l.code);
            for (what, n, v) in [("months", 12, &c.months), ("months_nominative", 12, &c.months_nominative), ("days", 7, &c.days), ("days_short", 7, &c.days_short), ("units", 4, &c.units)] {
                assert_eq!(v.len(), n, "{}: {what}", l.code);
                assert!(v.iter().all(|x| !x.is_empty()), "{}: {what} has an empty one", l.code);
            }
            assert_eq!(c.percent.matches("{}").count(), 1, "{}: percent", l.code);
            assert!(["{weekday}", "{day}", "{month}"].iter().all(|p| c.long_date.contains(p)), "{}: long_date", l.code);
            assert!(["{month}", "{year}"].iter().all(|p| c.month_year.contains(p)), "{}: month_year", l.code);
            let w = &c.words;
            assert!(w.days.len() == 7 && w.days.iter().chain([&w.today, &w.tomorrow, &w.hours, &w.minutes, &w.seconds, &w.timer]).all(|p| !p.is_empty()), "{}: @add_", l.code);
            assert!(w.short.iter().all(|s| w.days.iter().any(|d| d.contains(s))) && w.at.iter().all(|a| w.joiners.contains(a)), "{}: @add_short or @add_at", l.code);
        }
        let first = find("pl").unwrap().texts();
        for l in LOCALES.iter().skip(1) {
            let c = l.texts();
            let mut lines = HashSet::new();
            for line in l.source.lines().filter(|l| !l.starts_with('@')) {
                let (key, value) = line.split_once(" = ").expect("invalid translation entry");
                assert!(lines.insert(key), "{}: duplicate key: {key}", l.code);
                assert!(!value.trim().is_empty(), "{}: empty translation: {key}", l.code);
                if key.contains('|') {
                    assert_eq!(c.forms[key].len(), l.head().rule.forms(), "{}: forms of {key}", l.code);
                    assert!(c.forms[key].iter().all(|f| !f.is_empty()), "{}: empty form of {key}", l.code);
                } else {
                    assert_eq!(key.matches("{}").count(), value.matches("{}").count(), "{}: placeholders: {key}", l.code);
                }
            }
            let (a, b): (HashSet<_>, HashSet<_>) = (c.one.keys().collect(), first.one.keys().collect());
            assert_eq!(a, b, "{}: not the same texts as {}", l.code, "pl");
            let (a, b): (HashSet<_>, HashSet<_>) = (c.forms.keys().collect(), first.forms.keys().collect());
            assert_eq!(a, b, "{}: not the same forms as {}", l.code, "pl");
        }
    }
}
