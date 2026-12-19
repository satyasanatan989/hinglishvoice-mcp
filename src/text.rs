use anyhow::{ensure, Result};
use std::{collections::HashMap, fs, path::Path};
const DIGITS: [&str; 10] = [
    "शून्य",
    "एक",
    "दो",
    "तीन",
    "चार",
    "पाँच",
    "छह",
    "सात",
    "आठ",
    "नौ",
];
fn number(s: &str) -> String {
    let special = [
        "दस",
        "ग्यारह",
        "बारह",
        "तेरह",
        "चौदह",
        "पंद्रह",
        "सोलह",
        "सत्रह",
        "अठारह",
        "उन्नीस",
        "बीस",
    ];
    if !s.starts_with('0') {
        match s.parse::<usize>().unwrap_or(0) {
            n @ 10..=20 => return special[n - 10].into(),
            25 => return "पच्चीस".into(),
            30 => return "तीस".into(),
            40 => return "चालीस".into(),
            50 => return "पचास".into(),
            60 => return "साठ".into(),
            70 => return "सत्तर".into(),
            80 => return "अस्सी".into(),
            90 => return "नब्बे".into(),
            100 => return "सौ".into(),
            _ => (),
        }
    }
    s.bytes()
        .map(|c| DIGITS[(c - b'0') as usize])
        .collect::<Vec<_>>()
        .join(" ")
}
pub fn normalize(text: &str, dict: Option<&Path>) -> Result<String> {
    let mut map = HashMap::new();
    let user = if let Some(p) = dict {
        fs::read_to_string(p)?
    } else {
        String::new()
    };
    for l in include_str!("../words.txt").lines().chain(user.lines()) {
        let l = l.trim_start_matches('\u{feff}').trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        let (keys, v) = l
            .split_once(char::is_whitespace)
            .ok_or_else(|| anyhow::anyhow!("Expected key and pronunciation on line {l}"))?;
        for k in keys.split(',') {
            map.insert(k.to_ascii_lowercase(), v.trim());
        }
    }
    let mut out = String::new();
    let mut token = String::new();
    let mut prev = String::new();
    let mut quoted = false;
    for c in text.trim_start_matches('\u{feff}').chars().chain([' ']) {
        if quoted && c != '`' {
            out.push(c);
            continue;
        }
        if c.is_ascii_alphabetic() || c == '\'' || c.is_ascii_digit() {
            token.push(c);
            continue;
        }
        if !token.is_empty() {
            let k = token.to_ascii_lowercase();
            if k.bytes().all(|x| x.is_ascii_digit()) {
                out.push_str(&number(&k))
            } else if k == "ki"
                && matches!(
                    prev.as_str(),
                    "socha"
                        | "hai"
                        | "hain"
                        | "dekha"
                        | "suna"
                        | "pata"
                        | "karenge"
                        | "samjhenge"
                        | "jaante"
                        | "jante"
                )
            {
                out.push_str("कि")
            } else {
                out.push_str(map.get(&k).copied().unwrap_or(&token))
            }
            prev = k;
            token.clear();
        }
        match c {
            '%' => out.push_str(" प्रतिशत "),
            '`' => quoted = !quoted,
            _ => out.push(c),
        }
    }
    ensure!(!quoted, "Unclosed backtick in script");
    let out = out.split_whitespace().collect::<Vec<_>>().join(" ");
    ensure!(out.chars().any(char::is_alphanumeric), "Enter some words");
    Ok(out)
}
pub fn split(text: &str) -> Result<Vec<String>> {
    let mut parts = vec![];
    let mut buf = String::new();
    for sentence in text.split_inclusive(['।', '!', '?', '.']) {
        for word in sentence.split_whitespace() {
            ensure!(word.chars().count() <= 100, "Word too long");
            if buf.chars().count() + word.chars().count() + 1 > 100 && !buf.is_empty() {
                parts.push(std::mem::take(&mut buf));
            }
            if !buf.is_empty() {
                buf.push(' ')
            }
            buf.push_str(word);
        }
        if !buf.is_empty() {
            parts.push(std::mem::take(&mut buf));
        }
    }
    ensure!(
        !parts.is_empty() && parts.len() <= 80,
        "Use 1 to 80 phrases per run"
    );
    Ok(parts)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hinglish() {
        assert_eq!(
            normalize("Aaj hum food science ko decode karenge.", None).unwrap(),
            "आज हम फ़ूड साइंस को डीकोड करेंगे."
        );
    }
    #[test]
    fn numbers() {
        assert_eq!(normalize("20% aur 5", None).unwrap(), "बीस प्रतिशत और पाँच");
    }
    #[test]
    fn mixed() {
        assert_eq!(normalize("ये `main` hai", None).unwrap(), "ये main है");
    }
    #[test]
    fn chunk() {
        assert_eq!(split("आप कैसे हैं? सब ठीक है।").unwrap().len(), 2);
        assert!(split(&"a".repeat(105)).is_err());
    }
}
