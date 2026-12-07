pub mod meow {

    use std::fmt::format;

    use rand::{random_range, rngs::ThreadRng, seq::IndexedRandom};
    use regex::Regex;

    const nyaList: &'static [&'static str] = &[
        "mrrp", "mrrrp", "mrrrrp", "mrrrrrp", "meow", "nya", "nyaa", "nyaaa", "mrow", "mrrow",
        "mrrrow", "mrrrrow", "mew", "purr", "purrr", "purrrr", "purrrrr", "miau", "miauu", "myau",
        "myauu",
    ];

    const woofList: &'static [&'static str] = &[
        "woof", "bark", "bau", "bau bau", "arf", "wruff", "wan", "awruff", "bwoof", "ruff", "yip",
    ];

    const kaomojiList: &'static [&'static str] = &[
        " :3",
        " >w<",
        " >_<",
        " >_<;;",
        " >.<",
        " (๑╹ω╹๑ )",
        " ^^",
        " >.<<~",
        " <3",
        " (=^･ω･^=)",
    ];
    const unsureList: &'static [&'static str] = &["um,, ", "uhh.. ", "ettooo,. "];
    const wonderList: &'static [&'static str] = &[
        "wo-wondahoyy..~",
        "wonderhoy~!!",
        "wondahoyyy!!! >_<",
        "wonder... hoyyy!! >.<<~",
        "wo-wonderhoy..?",
        "minna~ isshonii ikuyo.. se~ no~ WONDAHOYYY~!!!",
    ];

    const wanMatch: &'static [&'static str] = &[
        r"^(w+o{2,}f+)",
        r"^(bark)+",
        r"^(ba+u+)",
        r"^(a+r+f+)",
        r"^(w?r+u+f+)",
        r"^(wan)+\b",
        r"^(awru?f+)",
        r"^(b(w+)o{2,}f+)",
        r"^(w(r+)u+f+)",
    ];
    const nyaMatch: &'static [&'static str] = &[
        r"^(m(r{2,})p)",
        r"^(m(e+)(o+)w)",
        r"^(m(r+)(o+)w)",
        r"^(p(u+)(r{2,}))",
        r"^(m(e+)(w+))",
        r"^(n(y+)(a+)+)",
        r"^((ps+))",
        r"^(m(i+)(a+)(u+))",
        r"^(m(y+)(a+)(u+))",
        r"^(m(a+)(u+))",
        r"^(m(a+)(o+))",
    ];

    fn random_additions(mut meow: String) -> String {
        let mut rng: ThreadRng = rand::rng();
        let random_additions = rand::random_range(0.0..1.0);
        if (random_additions >= 0.66) {
            meow.push_str("~?");
        } else if (random_additions <= 0.33) {
            meow.push_str("~");
        }
        if random_additions >= 0.25 {
            if let Some(pick) = kaomojiList.choose(&mut rng) {
                meow.push_str(pick);
            }
        }
        meow
    }

    fn gen_validmeow(is_other_animal: bool) -> String {
        let mut rng: ThreadRng = rand::rng();
        let mut meow = String::new();
        if let Some(pick) = nyaList.choose(&mut rng) {
            meow.push_str(pick);
        }
        if is_other_animal {
            if let Some(pick) = unsureList.choose(&mut rng) {
                meow = format!("{}{}", pick, meow);
            }
        }
        meow = random_additions(meow);
        meow
    }
    fn gen_validwoof(is_other_animal: bool) -> String {
        let mut rng: ThreadRng = rand::rng();
        let mut meow = String::new();
        if let Some(pick) = woofList.choose(&mut rng) {
            meow.push_str(pick);
        }
        if is_other_animal {
            if let Some(pick) = unsureList.choose(&mut rng) {
                meow = format!("{}{}", pick, meow);
            }
        }
        meow = random_additions(meow);
        meow
    }

    pub fn is_meow(message: &str) -> bool {
        let msg = message.to_lowercase();
        for regex_str in nyaMatch.iter() {
            let regex = Regex::new(regex_str).unwrap();
            if regex.is_match(&msg) {
                return true;
            }
        }
        false
    }
    pub fn meow_handler(message: &str) -> Option<String> {
        let msg = message.to_lowercase();
        let is_upper = message.to_uppercase() == message;
        for regex_str in nyaMatch.iter() {
            let regex = Regex::new(regex_str).unwrap();
            if regex.is_match(&msg) {
                if is_upper {
                    return Some("too loud >.<,,".to_string());
                } else {
                    return Some(gen_validmeow(false));
                }
            }
        }
        for regex_str in wanMatch.iter() {
            let regex = Regex::new(regex_str).unwrap();
            if regex.is_match(&msg) {
                if is_upper {
                    return Some("too loud >.<,,".to_string());
                } else {
                    return Some(gen_validwoof(true));
                }
            }
        }
        if msg == "kon" {
            if is_upper {
                return Some(format!(
                    "{} too loud >.<!!",
                    unsureList.choose(&mut rand::rng()).unwrap()
                ));
            } else {
                return Some(gen_validmeow(true));
            }
        }
        let regex = Regex::new(r"^(py(o+)n)").unwrap();
        if regex.is_match(&msg) {
            if is_upper {
                return Some(format!(
                    "{} too loud >.<!!",
                    unsureList.choose(&mut rand::rng()).unwrap()
                ));
            } else {
                return Some(gen_validmeow(true));
            }
        }
        let regex = Regex::new(r"^(gy(u+))").unwrap();
        if regex.is_match(&msg) {
            if is_upper {
                return Some("st-stop splashing water on me,~!! hisss!!!! >.< ".to_string());
            } else {
                return Some(format!(
                    "{} water puppy,.? d-dont get water on me >_<~!! hiss~!!!",
                    unsureList.choose(&mut rand::rng()).unwrap()
                ));
            }
        }
        let regex = Regex::new(r"^(aw(o+))").unwrap();
        if regex.is_match(&msg) {
            if is_upper {
                return Some(random_additions(format!(
                    "AW{}",
                    "O".repeat(random_range(0..8))
                )));
            } else {
                return Some(random_additions(format!(
                    "aw{}",
                    "o".repeat(random_range(0..8))
                )));
            }
        }
        let regex = Regex::new(r"^(w(a|o)nd(a|er)h(o+)(y+))").unwrap();
        if regex.is_match(&msg) {
            return Some(wonderList.choose(&mut rand::rng()).unwrap().to_string());
        }
        None
    }
}
