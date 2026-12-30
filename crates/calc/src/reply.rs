//! What the engine says, and the same as JSON. `docs/reply.md` tells what each part means.
use alloc::string::{String, ToString};

/// The answer to one entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reply {
    /// The entry as it was understood, or as it was typed.
    pub entry: String,
    /// The same in the notation for links.
    pub link: String,
    pub said: Said,
}

/// Each is a result of its own; none stands in for another.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Said {
    Number(Written),
    /// A whole number too long to write out.
    Huge(Long),
    True,
    False,
    /// There is no such number.
    No,
    /// What was asked for is proven not to exist.
    None,
    /// An open problem.
    Open,
    /// This engine cannot settle it.
    Cant,
    /// Too long or too much memory, whatever the budget.
    Much,
    /// Complete, but not mathematics.
    Pardon,
    /// Needs data that is not here.
    Offline,
    /// Understood, not built.
    NotYet,
    /// The start of something valid.
    Unfinished,
    /// The budget ran out.
    Over,
}

/// The digits of a number: `int.frac × 10^e`, cut and never rounded.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Written {
    pub negative: bool,
    pub int: String,
    pub frac: String,
    /// Whether there are more digits than these.
    pub more: bool,
    pub e: i64,
    pub exact: Option<String>,
}

/// What can be said about a whole number that is too long to write out.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Long {
    pub negative: bool,
    /// How many digits it has.
    pub count: Option<String>,
    pub first: Option<String>,
    pub last: String,
}

impl Reply {
    pub fn json(&self) -> String {
        let mut json = Json(String::from("{"));
        json.text("kind", self.said.kind());
        json.text("entry", &self.entry);
        json.text("link", &self.link);
        match &self.said {
            Said::Number(Written { negative, int, frac, more, e, exact }) => {
                json.sign(*negative);
                json.text("int", int);
                json.text("frac", frac);
                json.name("more");
                json.0.push_str(if *more { "true" } else { "false" });
                if *e != 0 {
                    json.name("e");
                    json.0.push_str(&e.to_string());
                }
                json.text_if_any("exact", exact);
            }
            Said::Huge(Long { negative, count, first, last }) => {
                json.sign(*negative);
                json.name("huge");
                json.0.push('{');
                json.text_if_any("count", count);
                json.text_if_any("first", first);
                json.text("last", last);
                json.0.push('}');
            }
            _ => {}
        }
        json.0.push('}');
        json.0
    }
}

impl Said {
    fn kind(&self) -> &'static str {
        match self {
            Said::Number(_) | Said::Huge(_) => "number",
            Said::True => "true",
            Said::False => "false",
            Said::No => "no",
            Said::None => "none",
            Said::Open => "open",
            Said::Cant => "cant",
            Said::Much => "much",
            Said::Pardon => "pardon",
            Said::Offline => "offline",
            Said::NotYet => "notyet",
            Said::Unfinished => "unfinished",
            Said::Over => "over",
        }
    }
}

/// An object while it is being written.
struct Json(String);

impl Json {
    /// The next member, up to its value. The names need no escapes.
    fn name(&mut self, name: &str) {
        if !self.0.ends_with('{') {
            self.0.push(',');
        }
        self.0.push('"');
        self.0.push_str(name);
        self.0.push_str("\":");
    }

    fn text(&mut self, name: &str, value: &str) {
        self.name(name);
        self.0.push('"');
        for c in value.chars() {
            match c {
                '"' | '\\' => self.0.extend(['\\', c]),
                '\0'..='\x1f' => {
                    self.0.push_str("\\u00");
                    self.0.extend([4, 0].map(|shift| char::from_digit(c as u32 >> shift & 15, 16).unwrap_or('0')));
                }
                _ => self.0.push(c),
            }
        }
        self.0.push('"');
    }

    fn text_if_any(&mut self, name: &str, value: &Option<String>) {
        if let Some(value) = value {
            self.text(name, value);
        }
    }

    /// U+2212, never a hyphen.
    fn sign(&mut self, negative: bool) {
        self.text("sign", if negative { "\u{2212}" } else { "" });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::format;

    fn json(entry: &str, link: &str, said: Said) -> String {
        Reply { entry: entry.into(), link: link.into(), said }.json()
    }

    fn written(negative: bool, int: &str, frac: &str, more: bool, e: i64, exact: Option<&str>) -> Said {
        Said::Number(Written { negative, int: int.into(), frac: frac.into(), more, e, exact: exact.map(String::from) })
    }

    #[test]
    fn numbers_as_in_the_description() {
        assert_eq!(
            json("0.1 + 0.2", "0.1 + 0.2", written(false, "0", "3", false, 0, None)),
            r#"{"kind":"number","entry":"0.1 + 0.2","link":"0.1 + 0.2","sign":"","int":"0","frac":"3","more":false}"#
        );
        assert_eq!(
            json("1 ÷ 3", "1 ÷ 3", written(false, "0", "33333", true, 0, Some("1/3"))),
            r#"{"kind":"number","entry":"1 ÷ 3","link":"1 ÷ 3","sign":"","int":"0","frac":"33333","more":true,"exact":"1/3"}"#
        );
        assert_eq!(
            json("−2^(−40)", "−2^(−40)", written(true, "9", "09494", true, -13, Some("−1/1099511627776"))),
            "{\"kind\":\"number\",\"entry\":\"−2^(−40)\",\"link\":\"−2^(−40)\",\"sign\":\"\u{2212}\",\"int\":\"9\",\
             \"frac\":\"09494\",\"more\":true,\"e\":-13,\"exact\":\"−1/1099511627776\"}"
        );
    }

    #[test]
    fn long_numbers_say_only_what_is_known() {
        let all = Long {
            negative: false,
            count: Some("369693100".into()),
            first: Some("42812477317574704803".into()),
            last: "99359681422627177289".into(),
        };
        assert_eq!(
            json("9^9^9", "9^9^9", Said::Huge(all)),
            r#"{"kind":"number","entry":"9^9^9","link":"9^9^9","sign":"","huge":{"count":"369693100","first":"42812477317574704803","last":"99359681422627177289"}}"#
        );
        let end = Long { negative: true, last: "40828233401045865289".into(), ..Long::default() };
        assert_eq!(
            json("x", "x", Said::Huge(end)),
            "{\"kind\":\"number\",\"entry\":\"x\",\"link\":\"x\",\"sign\":\"\u{2212}\",\"huge\":{\"last\":\"40828233401045865289\"}}"
        );
    }

    #[test]
    fn every_kind_has_its_own_name() {
        let kinds = [
            (Said::True, "true"),
            (Said::False, "false"),
            (Said::No, "no"),
            (Said::None, "none"),
            (Said::Open, "open"),
            (Said::Cant, "cant"),
            (Said::Much, "much"),
            (Said::Pardon, "pardon"),
            (Said::Offline, "offline"),
            (Said::NotYet, "notyet"),
            (Said::Unfinished, "unfinished"),
            (Said::Over, "over"),
        ];
        for (said, kind) in kinds {
            assert_eq!(json("a", "b", said), format!(r#"{{"kind":"{kind}","entry":"a","link":"b"}}"#));
        }
    }

    #[test]
    fn typed_text_cannot_break_out_of_its_quotes() {
        let typed = "\"\\/<script>\u{0}\u{1f}\t\n\u{7f}\u{2028}é𝜋";
        assert_eq!(
            json(typed, "", Said::Pardon),
            "{\"kind\":\"pardon\",\"entry\":\"\\\"\\\\/<script>\\u0000\\u001f\\u0009\\u000a\u{7f}\u{2028}é𝜋\",\"link\":\"\"}"
        );
    }
}
