//! Phone numbers. Matching follows 0.20.4 everywhere (`CallExtras.digitsOf`, `TalkRestore.digits`): two numbers are
//! the same when their last nine digits are, so "0400 111 222" and "+61 400 111 222" match. Showing a number follows
//! Australia's usual groups when "Format phone numbers" is on; numbers from elsewhere are shown as they were written.

/// The last nine digits of a number ("" when it has none, such as "Private").
pub fn digits(number: &str) -> String {
    let all: Vec<char> = number.chars().filter(char::is_ascii_digit).collect();
    let skip = all.len().saturating_sub(9);
    all.into_iter().skip(skip).collect()
}

/// Whether two numbers are the same number (today's rule). Numbers without digits never match.
pub fn same(a: &str, b: &str) -> bool {
    let (x, y) = (digits(a), digits(b));
    !x.is_empty() && x == y
}

/// Only the digits, with a leading `+` kept (what the dialpad and Android's call intents take).
pub fn dialable(number: &str) -> String {
    let t = number.trim();
    let mut out = String::new();
    if t.starts_with('+') {
        out.push('+');
    }
    for c in t.chars() {
        if c.is_ascii_digit() || c == '*' || c == '#' || c == ',' || c == ';' {
            out.push(c);
        }
    }
    out
}

/// Whether a number is hidden (no digits: "Private", "Unknown", empty).
pub fn hidden(number: &str) -> bool {
    !number.chars().any(|c| c.is_ascii_digit())
}

fn group(d: &str, sizes: &[usize]) -> String {
    let mut out = Vec::new();
    let mut rest = d;
    for &s in sizes {
        if rest.is_empty() {
            break;
        }
        let n = s.min(rest.len());
        let (a, b) = rest.split_at(n);
        out.push(a.to_string());
        rest = b;
    }
    if !rest.is_empty() {
        out.push(rest.to_string());
    }
    out.join(" ")
}

/// A number shown the Australian way when it's an Australian number: "0412 345 678", "(07) 4700 1234",
/// "1300 123 456", "13 12 34", "+61 412 345 678". Anything else comes back as it was written.
pub fn format_au(number: &str) -> String {
    let t = number.trim();
    let only: String = t.chars().filter(char::is_ascii_digit).collect();
    let typed_ok = t
        .chars()
        .all(|c| c.is_ascii_digit() || c == ' ' || c == '+' || c == '-' || c == '(' || c == ')');
    if !typed_ok {
        return t.to_string();
    }
    if t.starts_with('+') {
        if let Some(rest) = only.strip_prefix("61") {
            if rest.len() == 9 {
                return match rest.as_bytes().first() {
                    Some(b'4') | Some(b'5') => format!("+61 {}", group(rest, &[3, 3, 3])),
                    _ => format!("+61 {}", group(rest, &[1, 4, 4])),
                };
            }
        }
        return t.to_string();
    }
    match (only.len(), only.get(..2)) {
        (10, Some("04")) | (10, Some("05")) => group(&only, &[4, 3, 3]),
        (10, Some("13")) | (10, Some("18")) => group(&only, &[4, 3, 3]),
        (10, Some(p)) if p.starts_with('0') => {
            let (a, b) = only.split_at(2);
            format!("({a}) {}", group(b, &[4, 4]))
        }
        (6, Some("13")) => group(&only, &[2, 2, 2]),
        _ => t.to_string(),
    }
}

/// The keypad's letters for a digit (2 abc … 9 wxyz).
fn keypad_digit(c: char) -> Option<char> {
    let c = c.to_ascii_lowercase();
    Some(match c {
        'a'..='c' => '2',
        'd'..='f' => '3',
        'g'..='i' => '4',
        'j'..='l' => '5',
        'm'..='o' => '6',
        'p'..='s' => '7',
        't'..='v' => '8',
        'w'..='z' => '9',
        '0'..='9' => c,
        _ => return None,
    })
}

/// A name as keypad digits, word by word ("Sam Smith" → ["726", "76484"]).
pub fn keypad_words(name: &str) -> Vec<String> {
    name.split_whitespace()
        .map(|w| w.chars().filter_map(keypad_digit).collect::<String>())
        .filter(|w| !w.is_empty())
        .collect()
}

/// How the dialpad's typed digits match a contact: where in the number they are, or that a word of the name starts
/// with them on the keypad. `None` is no match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DialMatch {
    /// The digits are in the number, from this digit (for bold).
    Number(usize),
    /// A word of the name starts with them (the word's place).
    Name(usize),
}

/// Whether what's typed on the dialpad matches a contact (by number anywhere, or by a name word's start).
pub fn dial_match(typed: &str, name: &str, number: &str) -> Option<DialMatch> {
    let t: String = typed.chars().filter(char::is_ascii_digit).collect();
    if t.is_empty() {
        return None;
    }
    let n: String = number.chars().filter(char::is_ascii_digit).collect();
    if let Some(i) = n.find(&t) {
        return Some(DialMatch::Number(i));
    }
    keypad_words(name)
        .iter()
        .position(|w| w.starts_with(&t))
        .map(DialMatch::Name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn todays_matching_rule() {
        assert_eq!(digits("0400 111 222"), digits("+61 400 111 222"));
        assert_eq!(digits("(07) 4700 1234"), digits("+61 7 4700 1234"));
        assert_ne!(digits("0400 111 222"), digits("0400 111 223"));
        assert_eq!(digits("Private"), "");
        assert!(same("+61400111222", "0400 111 222"));
        assert!(!same("Private", "Unknown"));
        assert!(hidden(""));
        assert!(!hidden("000"));
    }

    #[test]
    fn australian_numbers_are_grouped() {
        assert_eq!(format_au("0412345678"), "0412 345 678");
        assert_eq!(format_au("0747001234"), "(07) 4700 1234");
        assert_eq!(format_au("1300123456"), "1300 123 456");
        assert_eq!(format_au("131234"), "13 12 34");
        assert_eq!(format_au("+61412345678"), "+61 412 345 678");
        assert_eq!(format_au("+61 7 4700 1234"), "+61 7 4700 1234");
        // elsewhere, and odd lengths: as written
        assert_eq!(format_au("+44 20 7946 0000"), "+44 20 7946 0000");
        assert_eq!(format_au("12345"), "12345");
        assert_eq!(format_au("Mum's work"), "Mum's work");
    }

    #[test]
    fn dialpad_matches_numbers_and_names() {
        assert_eq!(
            dial_match("111", "Sam", "0400 111 222"),
            Some(DialMatch::Number(4))
        );
        assert_eq!(
            dial_match("764", "Sam Smith", "0400"),
            Some(DialMatch::Name(1))
        );
        assert_eq!(dial_match("9", "Sam", "0400"), None);
        assert_eq!(dial_match("", "Sam", "0400"), None);
        assert_eq!(dialable(" +61 (400) 111-222 "), "+61400111222");
    }
}
