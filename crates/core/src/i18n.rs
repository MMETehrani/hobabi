//! English is the source language; the key is the English text itself.
use crate::date::{persian_digits, Date, JalaliDate};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

/// UI language; structured so `fa.txt` can be added alongside `pl.txt` later.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UiLang {
    #[default]
    En = 0,
    Pl = 1,
    Fa = 2,
}

static LANG: AtomicU8 = AtomicU8::new(UiLang::En as u8);

pub fn set_lang(lang: UiLang) {
    LANG.store(lang as u8, Ordering::Relaxed);
}
pub fn lang() -> UiLang {
    match LANG.load(Ordering::Relaxed) {
        1 => UiLang::Pl,
        2 => UiLang::Fa,
        _ => UiLang::En,
    }
}
pub fn set_polish(on: bool) {
    set_lang(if on { UiLang::Pl } else { UiLang::En });
}
pub fn polish() -> bool {
    lang() == UiLang::Pl
}

fn table() -> &'static HashMap<&'static str, &'static str> {
    static T: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    T.get_or_init(|| include_str!("pl.txt").lines().filter_map(|l| l.split_once(" = ")).collect())
}

pub fn tr(en: &'static str) -> &'static str {
    match lang() {
        UiLang::Pl => table().get(en).copied().unwrap_or(en),
        UiLang::En | UiLang::Fa => en,
    }
}
pub fn known(en: &str) -> bool {
    table().contains_key(en)
}

/// `n` of something, with Polish plural forms: `plural(5, "app", "apps", ["aplikacja", "aplikacje", "aplikacji"])`.
pub fn plural(n: u64, one: &str, many: &str, pl: [&str; 3]) -> String {
    let word = if polish() {
        match (n, n % 10, n % 100) {
            (1, ..) => pl[0],
            (_, 2..=4, t) if !(12..=14).contains(&t) => pl[1],
            _ => pl[2],
        }
    } else if n == 1 {
        one
    } else {
        many
    };
    format!("{n} {word}")
}

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const MONTHS_PL: [&str; 12] = ["stycznia", "lutego", "marca", "kwietnia", "maja", "czerwca", "lipca", "sierpnia", "września", "października", "listopada", "grudnia"];
const MONTHS_PL_NOM: [&str; 12] = ["Styczeń", "Luty", "Marzec", "Kwiecień", "Maj", "Czerwiec", "Lipiec", "Sierpień", "Wrzesień", "Październik", "Listopad", "Grudzień"];
const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const DAYS_PL: [&str; 7] = ["poniedziałek", "wtorek", "środa", "czwartek", "piątek", "sobota", "niedziela"];
const SHORT_PL: [&str; 7] = ["pon.", "wt.", "śr.", "czw.", "pt.", "sob.", "niedz."];
const MONTHS_FA: [&str; 12] = ["فروردین", "اردیبهشت", "خرداد", "تیر", "مرداد", "شهریور", "مهر", "آبان", "آذر", "دی", "بهمن", "اسفند"];
const DAYS_FA: [&str; 7] = ["دوشنبه", "سه‌شنبه", "چهارشنبه", "پنجشنبه", "جمعه", "شنبه", "یکشنبه"];
const SHORT_FA: [&str; 7] = ["د", "س", "چ", "پ", "ج", "ش", "ی"];

pub fn jalali_month(m: u8) -> &'static str {
    MONTHS_FA[(m.max(1) as usize - 1) % 12]
}
pub fn jalali_weekday(w: usize) -> &'static str {
    DAYS_FA[w % 7]
}
pub fn jalali_weekday_short(w: usize) -> &'static str {
    SHORT_FA[w % 7]
}
/// `جمعه ۴ دی`
pub fn jalali_short_date(d: Date) -> String {
    let j = JalaliDate::from_gregorian(d);
    format!("{} {} {}", jalali_weekday(d.weekday()), persian_digits(&j.d.to_string()), jalali_month(j.m))
}
/// `جمعه، ۴ دی ۱۴۰۵`
pub fn jalali_long_date(d: Date) -> String {
    let j = JalaliDate::from_gregorian(d);
    format!("{}، {} {} {}", jalali_weekday(d.weekday()), persian_digits(&j.d.to_string()), jalali_month(j.m), persian_digits(&j.y.to_string()))
}
/// `دی ۱۴۰۵`
pub fn jalali_month_title(j: JalaliDate) -> String {
    format!("{} {}", jalali_month(j.m), persian_digits(&j.y.to_string()))
}

pub fn weekday(w: usize) -> &'static str {
    if polish() {
        DAYS_PL[w % 7]
    } else {
        DAYS[w % 7]
    }
}
pub fn weekday_short(w: usize) -> &'static str {
    if polish() {
        SHORT_PL[w % 7]
    } else {
        &DAYS[w % 7][..3]
    }
}
pub fn month(m: u8) -> &'static str {
    let i = (m.max(1) as usize - 1) % 12;
    if polish() {
        MONTHS_PL_NOM[i]
    } else {
        MONTHS[i]
    }
}
/// Polish names of days are written small, but not at the beginning of a line.
pub fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}
/// `Thursday, December 24` / `czwartek, 24 grudnia`.
pub fn long_date(d: crate::date::Date) -> String {
    let i = (d.m.max(1) as usize - 1) % 12;
    if polish() {
        format!("{}, {} {}", weekday(d.weekday()), d.d, MONTHS_PL[i])
    } else {
        format!("{}, {} {}", weekday(d.weekday()), MONTHS[i], d.d)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plurals_and_dates() {
        let p = ["plik", "pliki", "plików"];
        let f = |n| plural(n, "file", "files", p);
        assert_eq!((f(1), f(2)), ("1 file".into(), "2 files".into()));
        set_polish(true);
        assert_eq!((0..7).map(|d| capital(weekday(d))).collect::<String>(), "PoniedziałekWtorekŚrodaCzwartekPiątekSobotaNiedziela");
        assert_eq!([f(1), f(3), f(5), f(12), f(22)], ["1 plik", "3 pliki", "5 plików", "12 plików", "22 pliki"].map(String::from));
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "czwartek, 24 grudnia");
        set_polish(false);
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "Thursday, December 24");
        assert_eq!(jalali_long_date(crate::date::Date::new(2026, 12, 25)), "جمعه، ۴ دی ۱۴۰۵");
        assert_eq!(jalali_short_date(crate::date::Date::new(2026, 12, 25)), "جمعه ۴ دی");
        assert_eq!(jalali_long_date(crate::date::Date::new(2026, 3, 21)), "شنبه، ۱ فروردین ۱۴۰۵");
    }
}
