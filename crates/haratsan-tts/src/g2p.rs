fn is_soft_letter(c: char) -> bool {
    matches!(c, 'я' | 'ё' | 'ю' | 'и' | 'ь' | 'е')
}

fn is_start_syl(c: char) -> bool {
    matches!(
        c,
        '#' | 'ъ' | 'ь' | 'а' | 'я' | 'о' | 'ё' | 'у' | 'ю' | 'э' | 'е' | 'и' | 'ы' | '-'
    )
}

fn is_other_token(s: &str) -> bool {
    matches!(s, "#" | "+" | "-" | "ь" | "ъ")
}

fn soft_hard_cons(c: char) -> Option<&'static str> {
    Some(match c {
        'б' => "b",
        'в' => "v",
        'г' | 'Г' => "g",
        'д' => "d",
        'з' => "z",
        'к' => "k",
        'л' => "l",
        'м' => "m",
        'н' => "n",
        'п' => "p",
        'р' => "r",
        'с' => "s",
        'т' => "t",
        'ф' => "f",
        'х' => "h",
        _ => return None,
    })
}

fn other_cons(c: char) -> Option<&'static str> {
    Some(match c {
        'ж' => "zh",
        'ц' => "c",
        'ч' => "ch",
        'ш' => "sh",
        'щ' => "sch",
        'й' => "j",
        _ => return None,
    })
}

fn vowel_base(c: char) -> Option<&'static str> {
    Some(match c {
        'а' | 'я' => "a",
        'у' | 'ю' => "u",
        'о' | 'ё' => "o",
        'э' | 'е' => "e",
        'и' => "i",
        'ы' => "y",
        _ => return None,
    })
}

type Phone = (String, u8);

fn pallatize(phones: &mut [Phone]) {
    if phones.is_empty() {
        return;
    }
    for i in 0..phones.len().saturating_sub(1) {
        let next_first = phones[i + 1].0.chars().next().unwrap_or('\0');
        let cur_first = phones[i].0.chars().next().unwrap_or('\0');

        if let Some(base) = soft_hard_cons(cur_first) {
            if is_soft_letter(next_first) {
                phones[i] = (format!("{base}j"), 0);
            } else {
                phones[i] = (base.to_string(), 0);
            }
        }
        if let Some(base) = other_cons(cur_first) {
            phones[i] = (base.to_string(), 0);
        }
    }
}

fn convert_vowels(phones: &[Phone]) -> Vec<String> {
    let mut new_phones = Vec::new();
    let mut prev = String::new();
    for phone in phones {
        let ch = phone.0.chars().next().unwrap_or('\0');
        if is_start_syl(prev.chars().next().unwrap_or('\0')) && matches!(ch, 'я' | 'ю' | 'е' | 'ё')
        {
            new_phones.push("j".to_string());
        }
        if let Some(v) = vowel_base(ch) {
            new_phones.push(format!("{v}{}", phone.1));
        } else {
            new_phones.push(phone.0.clone());
        }
        prev = phone.0.clone();
    }
    new_phones
}

pub(crate) fn convert(stressword: &str) -> String {
    let phones: String = format!("#{stressword}#");

    let mut stress_phones: Vec<Phone> = Vec::new();
    let mut stress: u8 = 0;
    for ch in phones.chars() {
        if ch == '+' {
            stress = 1;
        } else {
            stress_phones.push((ch.to_string(), stress));
            stress = 0;
        }
    }

    pallatize(&mut stress_phones);
    let phones = convert_vowels(&stress_phones);
    phones
        .into_iter()
        .filter(|x| !is_other_token(x))
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::convert;

    #[test]
    fn stressed_russian_words() {
        assert_eq!(convert("абстр+акция"), "a0 b s t r a1 k c i0 j a0");
        assert_eq!(convert("абстр+акцию"), "a0 b s t r a1 k c i0 j u0");
        assert_eq!(
            convert("абстракцион+истов"),
            "a0 b s t r a0 k c i0 o0 nj i1 s t o0 v"
        );
    }
}
