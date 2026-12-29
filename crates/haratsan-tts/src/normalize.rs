pub(crate) fn verbalize(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_ascii_digit() {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            let digits: String = chars[start..i].iter().collect();
            if !out.is_empty() && !out.ends_with(' ') {
                out.push(' ');
            }
            out.push_str(&speak_digits(&digits));
            if i < chars.len() && chars[i].is_alphanumeric() {
                out.push(' ');
            }
            continue;
        }
        let ch = chars[i];
        if keep_char(ch) {
            out.push(ch);
        } else if !out.ends_with(' ') && !out.is_empty() {
            out.push(' ');
        }
        i += 1;
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn keep_char(ch: char) -> bool {
    ch.is_alphabetic()
        || ch.is_whitespace()
        || matches!(
            ch,
            ',' | '.' | '?' | '!' | ';' | ':' | '"' | '(' | ')' | '-' | '\'' | '+' | '…'
        )
}

fn speak_digits(digits: &str) -> String {
    if digits.len() >= 10 || (digits.len() > 1 && digits.starts_with('0') && digits != "0") {
        return digits
            .chars()
            .map(|c| digit_word(c).to_string())
            .collect::<Vec<_>>()
            .join(" ");
    }
    match digits.parse::<u64>() {
        Ok(n) => cardinal(n),
        Err(_) => digits
            .chars()
            .map(|c| digit_word(c).to_string())
            .collect::<Vec<_>>()
            .join(" "),
    }
}

fn digit_word(ch: char) -> &'static str {
    match ch {
        '0' => "ноль",
        '1' => "один",
        '2' => "два",
        '3' => "три",
        '4' => "четыре",
        '5' => "пять",
        '6' => "шесть",
        '7' => "семь",
        '8' => "восемь",
        '9' => "девять",
        _ => "",
    }
}

fn cardinal(n: u64) -> String {
    if n < 1000 {
        return triple(n, false);
    }
    let mut parts = Vec::new();
    let billions = n / 1_000_000_000;
    let millions = (n / 1_000_000) % 1000;
    let thousands = (n / 1000) % 1000;
    let rest = n % 1000;
    if billions > 0 {
        parts.push(triple(billions, false));
        parts.push(plural(billions, "миллиард", "миллиарда", "миллиардов").into());
    }
    if millions > 0 {
        parts.push(triple(millions, false));
        parts.push(plural(millions, "миллион", "миллиона", "миллионов").into());
    }
    if thousands > 0 {
        parts.push(triple(thousands, true));
        parts.push(plural(thousands, "тысяча", "тысячи", "тысяч").into());
    }
    if rest > 0 {
        parts.push(triple(rest, false));
    }
    parts.join(" ")
}

fn triple(n: u64, feminine: bool) -> String {
    let n = n % 1000;
    if n == 0 {
        return String::new();
    }
    let mut parts = Vec::new();
    let hundreds = n / 100;
    let rest = n % 100;
    if hundreds > 0 {
        parts.push(
            match hundreds {
                1 => "сто",
                2 => "двести",
                3 => "триста",
                4 => "четыреста",
                5 => "пятьсот",
                6 => "шестьсот",
                7 => "семьсот",
                8 => "восемьсот",
                _ => "девятьсот",
            }
            .to_string(),
        );
    }
    if rest >= 20 {
        parts.push(
            match rest / 10 {
                2 => "двадцать",
                3 => "тридцать",
                4 => "сорок",
                5 => "пятьдесят",
                6 => "шестьдесят",
                7 => "семьдесят",
                8 => "восемьдесят",
                _ => "девяносто",
            }
            .to_string(),
        );
        let ones = rest % 10;
        if ones > 0 {
            parts.push(ones_word(ones, feminine).into());
        }
    } else if rest >= 10 {
        parts.push(
            match rest {
                10 => "десять",
                11 => "одиннадцать",
                12 => "двенадцать",
                13 => "тринадцать",
                14 => "четырнадцать",
                15 => "пятнадцать",
                16 => "шестнадцать",
                17 => "семнадцать",
                18 => "восемнадцать",
                _ => "девятнадцать",
            }
            .to_string(),
        );
    } else if rest > 0 {
        parts.push(ones_word(rest, feminine).into());
    }
    parts.join(" ")
}

fn ones_word(n: u64, feminine: bool) -> &'static str {
    match (n, feminine) {
        (1, true) => "одна",
        (1, false) => "один",
        (2, true) => "две",
        (2, false) => "два",
        (3, _) => "три",
        (4, _) => "четыре",
        (5, _) => "пять",
        (6, _) => "шесть",
        (7, _) => "семь",
        (8, _) => "восемь",
        (9, _) => "девять",
        _ => "",
    }
}

fn plural(n: u64, one: &'static str, few: &'static str, many: &'static str) -> &'static str {
    let n = n % 100;
    if (11..=14).contains(&n) {
        return many;
    }
    match n % 10 {
        1 => one,
        2..=4 => few,
        _ => many,
    }
}

#[cfg(test)]
mod tests {
    use super::verbalize;

    #[test]
    fn expands_clock_and_year() {
        assert_eq!(
            verbalize("Сейчас четверг, 24 декабря 2026, 02:18."),
            "Сейчас четверг, двадцать четыре декабря две тысячи двадцать шесть, ноль два: восемнадцать."
        );
    }

    #[test]
    fn expands_plain_eight() {
        assert_eq!(verbalize("кабинет 8"), "кабинет восемь");
    }

    #[test]
    fn strips_emoji() {
        assert_eq!(verbalize("Привет! 👋"), "Привет!");
    }
}
