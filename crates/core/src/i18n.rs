//! English is the source language; the key is the English text itself.
use crate::config::Lang;
use std::collections::HashMap;
#[cfg(not(test))]
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

#[cfg(not(test))]
static LANGUAGE: AtomicU8 = AtomicU8::new(Lang::En as u8);
// Do not change the date and time formats of other tests running in parallel.
#[cfg(test)]
thread_local! {
    static TEST_LANGUAGE: std::cell::Cell<Lang> = const { std::cell::Cell::new(Lang::En) };
}
pub fn set_language(lang: Lang) {
    #[cfg(test)]
    TEST_LANGUAGE.set(lang);
    #[cfg(not(test))]
    LANGUAGE.store(lang as u8, Ordering::Relaxed);
}
fn language() -> u8 {
    #[cfg(test)]
    {
        TEST_LANGUAGE.get() as u8
    }
    #[cfg(not(test))]
    {
        LANGUAGE.load(Ordering::Relaxed)
    }
}
pub fn polish() -> bool {
    language() == Lang::Pl as u8
}
pub fn russian() -> bool {
    language() == Lang::Ru as u8
}
pub fn ru_or<'a>(ru: &'a str, other: &'a str) -> &'a str {
    if russian() {
        ru
    } else {
        other
    }
}
type Table = HashMap<&'static str, &'static str>;
fn table(ru: bool) -> &'static Table {
    static PL: OnceLock<Table> = OnceLock::new();
    static RU: OnceLock<Table> = OnceLock::new();
    let (cell, data) = if ru { (&RU, include_str!("ru.txt")) } else { (&PL, include_str!("pl.txt")) };
    cell.get_or_init(|| data.lines().filter_map(|line| line.split_once(" = ")).collect())
}
pub fn tr(en: &'static str) -> &'static str {
    let ru = russian();
    if ru || polish() {
        return table(ru).get(en).copied().unwrap_or(en);
    }
    en
}
pub fn known(en: &str) -> bool {
    table(true).contains_key(en) && table(false).contains_key(en)
}

mod ru;

pub fn plural(n: u64, one: &str, many: &str, pl: [&str; 3]) -> String {
    let word = if russian() {
        ru::plural(n, one, many)
    } else if polish() {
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

const MONTHS_RU: [&str; 12] = ["января", "февраля", "марта", "апреля", "мая", "июня", "июля", "августа", "сентября", "октября", "ноября", "декабря"];
const MONTHS_RU_NOM: [&str; 12] = ["Январь", "Февраль", "Март", "Апрель", "Май", "Июнь", "Июль", "Август", "Сентябрь", "Октябрь", "Ноябрь", "Декабрь"];
const DAYS_RU: [&str; 7] = ["понедельник", "вторник", "среда", "четверг", "пятница", "суббота", "воскресенье"];
const SHORT_RU: [&str; 7] = ["пн", "вт", "ср", "чт", "пт", "сб", "вс"];
const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const MONTHS_PL: [&str; 12] = ["stycznia", "lutego", "marca", "kwietnia", "maja", "czerwca", "lipca", "sierpnia", "września", "października", "listopada", "grudnia"];
const MONTHS_PL_NOM: [&str; 12] = ["Styczeń", "Luty", "Marzec", "Kwiecień", "Maj", "Czerwiec", "Lipiec", "Sierpień", "Wrzesień", "Październik", "Listopad", "Grudzień"];
const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const DAYS_PL: [&str; 7] = ["poniedziałek", "wtorek", "środa", "czwartek", "piątek", "sobota", "niedziela"];
const SHORT_PL: [&str; 7] = ["pon.", "wt.", "śr.", "czw.", "pt.", "sob.", "niedz."];

pub fn weekday(w: usize) -> &'static str {
    if russian() {
        DAYS_RU[w % 7]
    } else if polish() {
        DAYS_PL[w % 7]
    } else {
        DAYS[w % 7]
    }
}
pub fn weekday_short(w: usize) -> &'static str {
    if russian() {
        SHORT_RU[w % 7]
    } else if polish() {
        SHORT_PL[w % 7]
    } else {
        &DAYS[w % 7][..3]
    }
}
pub fn month(m: u8) -> &'static str {
    let i = (m.max(1) as usize - 1) % 12;
    if russian() {
        MONTHS_RU_NOM[i]
    } else if polish() {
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
    if russian() {
        format!("{}, {} {}", weekday(d.weekday()), d.d, MONTHS_RU[i])
    } else if polish() {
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
        set_language(Lang::Pl);
        assert_eq!((0..7).map(|d| capital(weekday(d))).collect::<String>(), "PoniedziałekWtorekŚrodaCzwartekPiątekSobotaNiedziela");
        assert_eq!([f(1), f(3), f(5), f(12), f(22)], ["1 plik", "3 pliki", "5 plików", "12 plików", "22 pliki"].map(String::from));
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "czwartek, 24 grudnia");
        set_language(Lang::Ru);
        assert_eq!([f(1), f(3), f(5), f(11), f(14), f(21), f(22), f(111)], ["1 файл", "3 файла", "5 файлов", "11 файлов", "14 файлов", "21 файл", "22 файла", "111 файлов"].map(String::from));
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "четверг, 24 декабря");
        assert_eq!(tr("Start"), "Пуск");
        assert_eq!(crate::date::exact(90), "1 мин 30 с");
        assert!(table(false).keys().all(|k| known(k)));
        for (key, value) in table(true) {
            assert_eq!(key.matches("{}").count(), value.matches("{}").count());
            assert!(!value.is_empty());
        }
        set_language(Lang::En);
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "Thursday, December 24");
    }
}
