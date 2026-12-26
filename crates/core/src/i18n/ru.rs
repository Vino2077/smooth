//! Russian integer plurals. 11–14 are exceptions even in numbers such as 111 and 114.
fn russian_form(n: u64) -> usize {
    match (n % 10, n % 100) {
        (_, 11..=14) => 2,
        (1, _) => 0,
        (2..=4, _) => 1,
        _ => 2,
    }
}

pub fn plural<'a>(n: u64, one: &'a str, many: &'a str) -> &'a str {
    let words = match one {
        "file" => ["файл", "файла", "файлов"],
        "window" => ["окно", "окна", "окон"],
        "agent waits for you" => ["агент ждёт вас", "агента ждут вас", "агентов ждут вас"],
        "agent at work" => ["агент работает", "агента работают", "агентов работают"],
        "item" => ["элемент", "элемента", "элементов"],
        "character" => ["символ", "символа", "символов"],
        "day" => ["день", "дня", "дней"],
        "account with limits" => ["аккаунт с лимитами", "аккаунта с лимитами", "аккаунтов с лимитами"],
        "reset left to use" => ["доступный сброс", "доступных сброса", "доступных сбросов"],
        _ => [one, many, many],
    };
    words[russian_form(n)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn russian_endings() {
        let word = |n| plural(n, "window", "windows");
        for n in [1, 21, 101, 121] {
            assert_eq!(word(n), "окно");
        }
        for n in [2, 3, 4, 22, 104, 123] {
            assert_eq!(word(n), "окна");
        }
        for n in [0, 5, 10, 11, 12, 13, 14, 20, 25, 111, 114] {
            assert_eq!(word(n), "окон");
        }
    }
}
