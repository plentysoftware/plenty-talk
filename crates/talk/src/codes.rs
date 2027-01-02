//! One-time codes in a text (0.25.8; Declan, 2 Jan 2027: a bank's "card ending in 0900 … Code: 2123" sometimes
//! offered the card's digits). Found on the phone only, never sent anywhere. Each number that could be a code is
//! scored by the words around it: tied to a code word ("code is 2123", "2123 is your … code", "use 2123 to") it
//! counts most; a card's, account's, amount's, reference's, phone number's or time's words right before it (or a
//! unit after it) rule it out. One clear winner gives one Copy; when it's unclear, each likely code is offered on its
//! own (at most three), never joined. The research behind the words and weights: the inbox's Talk 0.25.8 code
//! research (made-up messages only).

/// A code word, how much it counts, and whether it can tie a number to itself ("code: 2123").
struct Cue {
    words: &'static str,
    weight: f32,
    ties: bool,
}

const fn cue(words: &'static str, weight: f32, ties: bool) -> Cue {
    Cue {
        words,
        weight,
        ties,
    }
}

/// The words that mark a code (lower case; matched on word edges).
const CUES: &[Cue] = &[
    cue("verification code", 3.0, true),
    cue("security code", 3.0, true),
    cue("one-time code", 3.0, true),
    cue("one time code", 3.0, true),
    cue("one-time passcode", 3.0, true),
    cue("one time passcode", 3.0, true),
    cue("one-time password", 3.0, true),
    cue("one time password", 3.0, true),
    cue("one-time pin", 3.0, true),
    cue("one time pin", 3.0, true),
    cue("one time", 3.0, false),
    cue("one-time", 3.0, false),
    cue("otp", 3.0, true),
    cue("passcode", 3.0, true),
    cue("2fa", 3.0, true),
    cue("two-factor", 3.0, true),
    cue("two factor", 3.0, true),
    cue("2-factor", 3.0, true),
    cue("two-step", 3.0, true),
    cue("authentication code", 3.0, true),
    cue("auth code", 3.0, true),
    cue("login code", 3.0, true),
    cue("log-in code", 3.0, true),
    cue("sign-in code", 3.0, true),
    cue("sign in code", 3.0, true),
    cue("access code", 3.0, true),
    cue("netcode", 3.0, true),
    cue("sms code", 3.0, true),
    cue("securecode", 3.0, true),
    cue("tan", 3.0, true),
    cue("mtan", 3.0, true),
    cue("smstan", 3.0, true),
    cue("etac", 3.0, true),
    cue("tac", 3.0, true),
    cue("code", 2.0, true),
    cue("pin", 2.0, true),
    cue("token", 2.0, true),
    cue("verify", 2.0, false),
    cue("verification", 2.0, false),
    cue("authenticate", 2.0, false),
    cue("validation", 2.0, false),
    cue("password", 1.0, true),
    cue("sign in", 1.0, false),
    cue("sign-in", 1.0, false),
    cue("log in", 1.0, false),
    cue("login", 1.0, false),
    cue("p/w", 1.0, true),
    // other languages (the research's lists; the common ones)
    cue("验证码", 3.0, true),
    cue("驗證碼", 3.0, true),
    cue("校验码", 3.0, true),
    cue("校驗碼", 3.0, true),
    cue("动态码", 3.0, true),
    cue("動態碼", 3.0, true),
    cue("动态密码", 3.0, true),
    cue("認證碼", 3.0, true),
    cue("认证码", 3.0, true),
    cue("安全码", 3.0, true),
    cue("确认码", 3.0, true),
    cue("取件码", 3.0, true),
    cue("密码", 2.0, true),
    cue("mã xác thực", 3.0, true),
    cue("ma xac thuc", 3.0, true),
    cue("mã xác nhận", 3.0, true),
    cue("ma xac nhan", 3.0, true),
    cue("mã otp", 3.0, true),
    cue("ma otp", 3.0, true),
    cue("mã bảo mật", 3.0, true),
    cue("mật khẩu", 2.0, true),
    cue("رمز التحقق", 3.0, true),
    cue("رمز التأكيد", 3.0, true),
    cue("كود التفعيل", 3.0, true),
    cue("رمز", 2.0, true),
    cue("كود", 2.0, true),
    cue("सत्यापन कोड", 3.0, true),
    cue("कोड", 2.0, true),
    cue("ओटीपी", 3.0, true),
    cue("ਤਸਦੀਕ ਕੋਡ", 3.0, true),
    cue("ਕੋਡ", 2.0, true),
    cue("ਓਟੀਪੀ", 3.0, true),
    cue("κωδικός επαλήθευσης", 3.0, true),
    cue("κωδικός ασφαλείας", 3.0, true),
    cue("κωδικός", 2.0, true),
    cue("κωδικό", 2.0, true),
    cue("codice di verifica", 3.0, true),
    cue("codice di sicurezza", 3.0, true),
    cue("codice", 2.0, true),
    cue("código de verificación", 3.0, true),
    cue("código de seguridad", 3.0, true),
    cue("código", 2.0, true),
    cue("codigo", 2.0, true),
    cue("clave", 2.0, true),
    cue("인증번호", 3.0, true),
    cue("認証コード", 3.0, true),
    cue("確認コード", 3.0, true),
    cue("код", 2.0, true),
    cue("einmalkennwort", 3.0, true),
    cue("code de vérification", 3.0, true),
    cue("code de sécurité", 3.0, true),
];

/// Words with "code" in them that aren't about a one-time code.
const NOT_CODES: &[&str] = &[
    "barcode",
    "bar code",
    "qr code",
    "postcode",
    "post code",
    "zip code",
    "area code",
    "dress code",
    "source code",
    "code of conduct",
    "promo code",
    "discount code",
    "coupon code",
    "voucher code",
    "referral code",
    "gift card",
];

/// A message about a discount, not a sign-in.
const PROMOS: &[&str] = &[
    "promo code",
    "discount code",
    "coupon",
    "voucher",
    "gift card",
    "referral code",
    "% off",
    "优惠码",
    "mã giảm giá",
    "codice sconto",
    "código de descuento",
    "cupón",
];

/// Words right before a number that say it isn't the code: a card's, an account's, a reference, money, a phone
/// number, a postcode, or a code gone.
const NOT_BEFORE: &[&str] = &[
    "card ending in",
    "card ending with",
    "card ending",
    "ending in",
    "ending with",
    "ends in",
    "ends with",
    "ending",
    "last 4",
    "last four",
    "last digits",
    "card no",
    "card number",
    "card",
    "account",
    "acct",
    "a/c",
    "acc no",
    "bsb",
    "payid",
    "member no",
    "customer no",
    "ref",
    "reference",
    "receipt",
    "order",
    "order no",
    "invoice",
    "transaction id",
    "txn",
    "confirmation number",
    "booking",
    "tracking",
    "consignment",
    "ticket",
    "case",
    "claim",
    "amount",
    "total",
    "balance",
    "available",
    "payment of",
    "purchase of",
    "charge",
    "debit",
    "credit",
    "call",
    "call us on",
    "phone",
    "ph",
    "tel",
    "contact",
    "hotline",
    "text",
    "reply",
    "postcode",
    "nsw",
    "vic",
    "qld",
    "tas",
    "previous",
    "old",
    "尾号",
    "尾號",
    "卡号",
    "账户",
    "帳戶",
    "订单",
    "訂單",
    "金额",
    "金額",
    "tài khoản",
    "tai khoan",
    "mã gd",
    "ma gd",
    "số tiền",
    "so tien",
    "lh",
    "thẻ",
    "بطاقة",
    "حساب",
    "مبلغ",
    "खाता",
    "राशि",
    "κάρτα",
    "λήγει σε",
    "που λήγει σε",
    "λογαριασμός",
    "ποσό",
    "carta",
    "conto",
    "importo",
    "tarjeta",
    "terminada en",
    "cuenta",
    "importe",
    "monto",
    "referencia",
    "pedido",
];

/// Words right after a number that say it's an amount, a time or a code that's gone (how much it counts against).
const NOT_AFTER: &[(&str, f32)] = &[
    ("has expired", 6.0),
    ("expired", 6.0),
    ("is no longer valid", 6.0),
    ("min", 3.0),
    ("mins", 3.0),
    ("minute", 3.0),
    ("minutes", 3.0),
    ("hour", 3.0),
    ("hours", 3.0),
    ("hrs", 3.0),
    ("day", 3.0),
    ("days", 3.0),
    ("seconds", 3.0),
    ("secs", 3.0),
    ("aud", 3.0),
    ("usd", 3.0),
    ("nzd", 3.0),
    ("gbp", 3.0),
    ("eur", 3.0),
    ("vnd", 3.0),
    ("dollars", 3.0),
    ("points", 3.0),
    ("元", 3.0),
    ("phút", 3.0),
    ("phut", 3.0),
    ("دقائق", 3.0),
    ("मिनट", 3.0),
    ("λεπτά", 3.0),
    ("minuti", 3.0),
    ("minutos", 3.0),
];

/// The words that tie a number to the code word before them ("code is 2123", "codice è: 410372").
const FILLERS: &[&str] = &[
    "is",
    "are",
    "was",
    "be",
    "will",
    "here",
    "now",
    "number",
    "no",
    "è",
    "es",
    "là",
    "ist",
    "est",
    "é",
    "είναι",
    "هو",
    "是",
    "为",
    "為",
];

/// "is", in the languages the research covers: "… code … is 2123" ties the number to the sentence's code word.
const IS_WORDS: &[&str] = &[
    "is",
    "are",
    "was",
    "είναι",
    "es",
    "è",
    "là",
    "ist",
    "est",
    "é",
    "هو",
];

/// The words before a number that ask for it to be typed ("use 730155 to", "enter 3391").
const ASKS: &[&str] = &["use", "enter", "type", "input", "quote"];

/// Currency signs (a number right after one is an amount).
const MONEY: &str = "$£€¥₹";

/// Below this a number isn't offered at all.
const AT_LEAST: f32 = 0.5;
/// A number this far ahead of the next is the only one offered.
const CLEAR_BY: f32 = 2.0;
/// How many are offered at most when it's unclear.
const AT_MOST: usize = 3;
/// How far (characters) a code word still counts towards a number.
const NEAR: f32 = 40.0;
/// How far back (characters) a card's, account's or amount's words rule a number out.
const NOT_NEAR: usize = 15;

/// One number that could be the code.
#[derive(Debug, Clone)]
struct Candidate {
    /// What's copied: digits only (or the letters and digits as sent).
    value: String,
    /// Where it is, in characters.
    start: usize,
    end: usize,
    /// How it's written: 4 to 8 digits, grouped ("123 456"), after a short prefix ("G-"), or letters and digits.
    digits: usize,
    grouped: bool,
    prefixed: bool,
    mixed: bool,
    letters_only: bool,
}

/// A code word found: where, how much it counts, whether it ties.
#[derive(Debug, Clone, Copy)]
struct Found {
    start: usize,
    end: usize,
    weight: f32,
    ties: bool,
}

/// Digits in other scripts as ASCII (Arabic-Indic, Persian, Devanagari, Gurmukhi, full width), a no-break space as a
/// space; one character for one, so places stay the same.
fn plain(c: char) -> char {
    let c = match c {
        '\u{00A0}' | '\u{202F}' | '\u{2007}' => ' ',
        c => c,
    };
    for base in [0x0660u32, 0x06F0, 0x0966, 0x0A66, 0xFF10] {
        let n = c as u32;
        if (base..base + 10).contains(&n) {
            return char::from_digit(n - base, 10).unwrap_or(c);
        }
    }
    c
}

/// One lower-case character for each character (so places stay the same).
fn lower(c: char) -> char {
    let mut l = c.to_lowercase();
    match (l.next(), l.next()) {
        (Some(x), None) => x,
        _ => c,
    }
}

fn is_wordish(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Where `needle` is in `hay` on word edges (places in characters), each place once.
fn find_all(hay: &[char], needle: &str) -> Vec<(usize, usize)> {
    let n: Vec<char> = needle.chars().collect();
    let mut out = Vec::new();
    if n.is_empty() || n.len() > hay.len() {
        return out;
    }
    let edge_first = n.first().is_some_and(|c| is_wordish(*c));
    let edge_last = n.last().is_some_and(|c| is_wordish(*c));
    // scripts written without spaces (Chinese, Japanese, Korean) have no word edges
    let spaced = !n.iter().any(|c| ('\u{2E80}'..='\u{D7FF}').contains(c));
    for i in 0..=hay.len() - n.len() {
        if hay.get(i..i + n.len()) != Some(n.as_slice()) {
            continue;
        }
        let before_ok =
            !spaced || !edge_first || i == 0 || !hay.get(i - 1).is_some_and(|c| is_wordish(*c));
        let after_ok =
            !spaced || !edge_last || !hay.get(i + n.len()).is_some_and(|c| is_wordish(*c));
        if before_ok && after_ok {
            out.push((i, i + n.len()));
        }
    }
    out
}

fn text_of(cs: &[char], a: usize, b: usize) -> String {
    cs.get(a..b.min(cs.len()))
        .map(|s| s.iter().collect())
        .unwrap_or_default()
}

/// A sentence ends here.
fn ends_sentence(c: char) -> bool {
    matches!(c, '.' | '!' | '?' | '\n' | '。' | '！' | '？' | '।' | ';')
}

/// How many sentence ends there are between two places ('.' between digits, as in "12.50", doesn't count).
fn sentence_ends(cs: &[char], a: usize, b: usize) -> usize {
    (a..b)
        .filter(|&i| {
            let c = cs.get(i).copied().unwrap_or(' ');
            if !ends_sentence(c) {
                return false;
            }
            if c == '.' {
                let next = cs.get(i + 1).copied().unwrap_or(' ');
                return !next.is_alphanumeric();
            }
            true
        })
        .count()
}

/// The origin-bound last line ("@example.com #739104", WebOTP and Apple's): its code.
fn origin_code(text: &str) -> Option<String> {
    let last = text.lines().rev().find(|l| !l.trim().is_empty())?.trim();
    let rest = last.strip_prefix('@')?;
    let (domain, after) = rest.split_once(' ')?;
    if domain.is_empty() || !domain.contains('.') {
        return None;
    }
    let code = after.trim_start().strip_prefix('#')?;
    let code: String = code.chars().take_while(|c| !c.is_whitespace()).collect();
    (!code.is_empty() && code.chars().all(char::is_alphanumeric)).then_some(code)
}

/// The text with what can't hold the code blanked out, place for place: links, addresses, domains, an app's
/// retriever hash on the last line, "<#>" at the start.
fn blank_out(cs: &mut [char]) {
    // "<#>" or "[#]" at the start
    for p in ["<#>", "[#]"] {
        let p: Vec<char> = p.chars().collect();
        if cs.get(..3) == Some(&p[..]) {
            for c in cs.iter_mut().take(3) {
                *c = ' ';
            }
        }
    }
    // each space-free piece that's a link, an email address or a domain
    let mut i = 0;
    while i < cs.len() {
        if cs.get(i).is_some_and(|c| c.is_whitespace()) {
            i += 1;
            continue;
        }
        let mut j = i;
        while cs.get(j).is_some_and(|c| !c.is_whitespace()) {
            j += 1;
        }
        let piece: String = text_of(cs, i, j).to_lowercase();
        let trimmed = piece.trim_end_matches(['.', ',', ')', '!', '?']);
        let dotted = trimmed.split('.').collect::<Vec<_>>().windows(2).any(|w| {
            w.first()
                .is_some_and(|a| a.chars().any(char::is_alphabetic))
                && w.get(1)
                    .is_some_and(|b| b.len() >= 2 && b.chars().all(|c| c.is_ascii_alphabetic()))
        });
        let link = piece.contains("://")
            || piece.starts_with("www.")
            || (piece.contains('@') && !piece.starts_with('@') && piece.contains('.'))
            || dotted;
        if link {
            for c in cs.iter_mut().take(j).skip(i) {
                *c = ' ';
            }
        }
        i = j;
    }
    // the last line an app adds for Android's SMS retriever: 11 letters, digits, + or /
    let text: String = cs.iter().collect();
    if let Some(last) = text.lines().rev().find(|l| !l.trim().is_empty()) {
        let t = last.trim();
        if t.chars().count() == 11
            && t.chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '/')
            && t.chars().any(|c| c.is_ascii_digit())
        {
            let start = text
                .rfind(t)
                .map(|b| text.get(..b).map_or(0, |s| s.chars().count()));
            if let Some(s) = start {
                for c in cs.iter_mut().skip(s).take(11) {
                    *c = ' ';
                }
            }
        }
    }
}

/// Every number (and letters-and-digits word) that could be a code, with the ones that can't be left out: part of a
/// phone or card number (more than 8 digits, or three groups), a date, a time, an amount, a masked card.
fn candidates(cs: &[char]) -> Vec<Candidate> {
    let mut out = Vec::new();
    let digit = |i: usize| cs.get(i).is_some_and(char::is_ascii_digit);
    let ascii_letter = |i: usize| cs.get(i).is_some_and(char::is_ascii_alphabetic);
    let at = |i: usize| cs.get(i).copied().unwrap_or(' ');
    let mut i = 0;
    while i < cs.len() {
        // letters and digits in one word ("4KX7T2", "123ABC78"), or letters alone (kept only when tied: "QGFDAE")
        if cs.get(i).is_some_and(char::is_ascii_alphanumeric)
            && (i == 0 || !cs.get(i - 1).is_some_and(|c| c.is_alphanumeric()))
        {
            let mut j = i;
            while cs.get(j).is_some_and(char::is_ascii_alphanumeric) {
                j += 1;
            }
            let word: String = text_of(cs, i, j);
            let after_word = cs.get(j).is_some_and(|c| c.is_alphanumeric());
            let has_digit = word.chars().any(|c| c.is_ascii_digit());
            let has_letter = word.chars().any(|c| c.is_ascii_alphabetic());
            let lowers = word
                .chars()
                .collect::<Vec<_>>()
                .windows(3)
                .any(|w| w.iter().all(char::is_ascii_lowercase));
            let n = word.chars().count();
            if !after_word && has_letter && (5..=8).contains(&n) && !lowers {
                let upper = word.chars().all(|c| c.is_ascii_uppercase());
                if has_digit || upper {
                    out.push(Candidate {
                        value: word.clone(),
                        start: i,
                        end: j,
                        digits: 0,
                        grouped: false,
                        prefixed: false,
                        mixed: has_digit,
                        letters_only: !has_digit,
                    });
                }
            }
            if has_letter {
                // a prefix like "G-" or "FB-" before the digits is read below; anything else in the word is done
                let short = (1..=3).contains(&n) && word.chars().all(|c| c.is_ascii_uppercase());
                if !(short && at(j) == '-' && digit(j + 1)) {
                    i = j.max(i + 1);
                    continue;
                }
                i = j + 1;
                continue_digits(cs, &mut out, i, true);
                while digit(i) {
                    i += 1;
                }
                continue;
            }
        }
        if digit(i) && !digit(i.wrapping_sub(1)) && !ascii_letter(i.wrapping_sub(1)) {
            continue_digits(cs, &mut out, i, false);
            let mut j = i;
            while digit(j)
                || ((at(j) == ' ' || at(j) == '-') && digit(j + 1) && digit(j.wrapping_sub(1)))
            {
                j += 1;
            }
            i = j.max(i + 1);
            continue;
        }
        i += 1;
    }
    out
}

/// The numbers starting at `i`: one run of 4 to 8 digits, or two or three groups (3 3, 4 4, 3-4, 2 2 2) taken
/// together; a run of groups that's longer is a phone, card or account number and gives none.
fn continue_digits(cs: &[char], out: &mut Vec<Candidate>, i: usize, prefixed: bool) {
    let digit = |i: usize| cs.get(i).is_some_and(char::is_ascii_digit);
    let at = |i: usize| cs.get(i).copied().unwrap_or(' ');
    let mut groups: Vec<(usize, usize)> = Vec::new();
    let mut seps: Vec<char> = Vec::new();
    let mut j = i;
    loop {
        let s = j;
        while digit(j) {
            j += 1;
        }
        groups.push((s, j));
        if (at(j) == ' ' || at(j) == '-') && digit(j + 1) && groups.len() < 6 {
            seps.push(at(j));
            j += 1;
            continue;
        }
        break;
    }
    let end = groups.last().map_or(i, |g| g.1);
    // what's around it: a decimal, a time, a date, a percentage, money, a + (a phone number), a letter after it
    let before = if prefixed { ' ' } else { at(i.wrapping_sub(1)) };
    let before2 = at(i.wrapping_sub(2));
    let after = at(end);
    let after2 = at(end + 1);
    if (matches!(before, '.' | ',') && before2.is_ascii_digit())
        || (matches!(before, ':' | '/') && before2.is_ascii_digit())
        || before == '/'
        || before == '+'
        || MONEY.contains(before)
        || (MONEY.contains(before2) && before == ' ')
        || (matches!(after, '.' | ',' | ':' | '/') && after2.is_ascii_digit())
        || after == '%'
        || after == '/'
        || after.is_ascii_alphabetic()
    {
        return;
    }
    // a masked card before it: "xxxx0900", "**0900", "•• 0900", "…0900"
    let mut k = i;
    while k > 0 && at(k - 1) == ' ' {
        k -= 1;
    }
    let mut masks = 0;
    while k > 0 && matches!(at(k - 1), 'x' | 'X' | '*' | '•' | '…') {
        masks += 1;
        k -= 1;
    }
    if masks >= 2 || (masks == 1 && at(i.wrapping_sub(1)) == '…') {
        return;
    }
    let lens: Vec<usize> = groups.iter().map(|g| g.1 - g.0).collect();
    let total: usize = lens.iter().sum();
    let value = |from: usize, to: usize| -> String {
        groups
            .get(from..to)
            .unwrap_or(&[])
            .iter()
            .map(|g| text_of(cs, g.0, g.1))
            .collect()
    };
    let push = |out: &mut Vec<Candidate>, from: usize, to: usize, grouped: bool| {
        let (Some(a), Some(b)) = (
            groups.get(from),
            to.checked_sub(1).and_then(|t| groups.get(t)),
        ) else {
            return;
        };
        let v = value(from, to);
        out.push(Candidate {
            digits: v.len(),
            value: v,
            start: a.0,
            end: b.1,
            grouped,
            prefixed,
            mixed: false,
            letters_only: false,
        });
    };
    match lens.as_slice() {
        [n] if (4..=8).contains(n) => push(out, 0, 1, false),
        [a, b] => {
            let shaped = matches!((a, b), (3, 3) | (4, 4) | (3, 4));
            if shaped {
                // taken together (kept only when a code word ties it, or it's written with a dash)
                push(out, 0, 2, true);
            }
            // each on its own too, when they aren't one number ("SHOP 0900 2123")
            if seps.first() == Some(&' ') {
                if (4..=8).contains(a) {
                    push(out, 0, 1, false);
                }
                if (4..=8).contains(b) {
                    push(out, 1, 2, false);
                }
            }
        }
        [2, 2, 2] => push(out, 0, 3, true),
        _ => {}
    }
    let _ = total;
}

/// Every code word in the text (what's in "barcode", "postcode" and the like left out).
fn cues_in(lc: &[char]) -> Vec<Found> {
    let mut not: Vec<(usize, usize)> = Vec::new();
    for n in NOT_CODES {
        not.extend(find_all(lc, n));
    }
    let mut out: Vec<Found> = Vec::new();
    for c in CUES {
        for (s, e) in find_all(lc, c.words) {
            if not.iter().any(|(a, b)| s < *b && *a < e) {
                continue;
            }
            // a longer cue already here (verification code) counts once
            if out.iter().any(|f| f.start <= s && e <= f.end) {
                continue;
            }
            out.retain(|f| !(s <= f.start && f.end <= e));
            out.push(Found {
                start: s,
                end: e,
                weight: c.weight,
                ties: c.ties,
            });
        }
    }
    out
}

/// The words between a code word and a number tie them: only spaces, ":", "=", "-", quotes, brackets and "is".
fn tied_between(between: &str) -> bool {
    let rest: String = between
        .chars()
        .map(|c| {
            if matches!(
                c,
                ':' | '=' | '-' | '"' | '\'' | '«' | '»' | '「' | '」' | '(' | '[' | '“' | '”'
            ) {
                ' '
            } else {
                c
            }
        })
        .collect();
    let words: Vec<&str> = rest.split_whitespace().collect();
    words.len() <= 2 && words.iter().all(|w| FILLERS.contains(w))
}

/// "2123 is your … code", "551203 is OTP for", "5820164 as Microsoft account security code": the code word after
/// the number ties it.
fn tied_after(lc: &[char], end: usize, cues: &[Found]) -> bool {
    let rest = text_of(lc, end, (end + 80).min(lc.len()));
    let cleaned: String = rest
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '/' || c == '-' {
                c
            } else {
                ' '
            }
        })
        .collect();
    let words: Vec<&str> = cleaned.split_whitespace().collect();
    let Some(first) = words.first() else {
        return false;
    };
    if *first != "is" && *first != "as" {
        return false;
    }
    // the characters where each word after "is" ends, to find the cue that starts there
    let after_is = rest.find(first).map_or(0, |b| b + first.len());
    let from = end + rest.get(..after_is).map_or(0, |s| s.chars().count());
    let limit = {
        // up to "your"/"the" and five words after it, or straight after "is"
        let mut n = 0;
        let mut k = from;
        let mut seen = 0;
        while k < lc.len() && seen < 7 {
            let c = lc.get(k).copied().unwrap_or(' ');
            if ends_sentence(c) && c != '.' {
                break;
            }
            if c == '.' && !lc.get(k + 1).is_some_and(|x| x.is_alphanumeric()) {
                break;
            }
            if c.is_whitespace() {
                if n > 0 {
                    seen += 1;
                }
                n = 0;
            } else {
                n += 1;
            }
            k += 1;
        }
        k
    };
    cues.iter()
        .any(|f| f.ties && f.start >= from && f.start < limit)
}

/// "use 730155 to", "enter 3391": the word straight before the number asks for it to be typed.
fn asked_for(lc: &[char], c: &Candidate) -> bool {
    let before = text_of(lc, c.start.saturating_sub(12), c.start);
    let w: Vec<&str> = before
        .split(|ch: char| !ch.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    w.last().is_some_and(|l| ASKS.contains(l)) && before.trim_end().len() < before.len()
}

/// How well each number fits being the code (higher is better), and whether a code word ties it.
fn score(
    cs: &[char],
    lc: &[char],
    c: &Candidate,
    cues: &[Found],
    nots: &[(usize, usize)],
) -> (f32, bool) {
    let mut s = 0.0;
    // tied to a code word before it ("code is 2123", "验证码213706", "enter this code: 882731")
    let tied_before = cues
        .iter()
        .any(|f| f.ties && f.end <= c.start && tied_between(&text_of(lc, f.end, c.start)));
    // asked for: "use 730155 to", "enter 3391"
    let asked = asked_for(lc, c);
    let tied = tied_before || asked || tied_after(lc, c.end, cues);
    if tied {
        s += 6.0;
    } else {
        // "… passcode for a purchase … is 2123": "is" straight before it, a code word earlier in the sentence
        let before = text_of(lc, c.start.saturating_sub(10), c.start);
        let before = before.trim_end_matches([' ', ':']);
        let last_word = before
            .rsplit(|ch: char| !ch.is_alphanumeric())
            .next()
            .unwrap_or("");
        let said_is = IS_WORDS.contains(&last_word)
            || text_of(lc, c.start.saturating_sub(2), c.start).trim() == ":";
        if said_is
            && cues.iter().any(|f| {
                f.weight >= 2.0 && f.end <= c.start && sentence_ends(cs, f.end, c.start) == 0
            })
        {
            s += 4.0;
        }
    }
    // near code words: the nearer the more, in its sentence (a code word in the sentence before counts half)
    for f in cues {
        let (d, ends) = if f.end <= c.start {
            (c.start - f.end, sentence_ends(cs, f.end, c.start))
        } else if f.start >= c.end {
            // a code word after it counts only in its own sentence
            (f.start - c.end, sentence_ends(cs, c.end, f.start) * 2)
        } else {
            continue;
        };
        let by = match ends {
            0 => 1.0,
            1 if f.end <= c.start => 0.5,
            _ => 0.0,
        };
        let near = (1.0 - d as f32 / NEAR).max(0.0);
        s += f.weight * near * by;
    }
    // how it's written
    s += match (c.mixed, c.letters_only, c.digits) {
        (true, _, _) => 0.4,
        (_, true, _) => 0.0,
        (_, _, 6) => 1.5,
        (_, _, 8) => 1.0,
        (_, _, 4) => 0.8,
        _ => 0.6,
    };
    if c.grouped {
        s += 1.0;
    }
    if c.prefixed {
        s += 2.0;
    }
    let just_before = cs.get(c.start.wrapping_sub(1)).copied().unwrap_or(' ');
    let before2 = cs.get(c.start.wrapping_sub(2)).copied().unwrap_or(' ');
    if matches!(just_before, '"' | '\'' | '(' | '[' | '「' | '“')
        || (just_before == ' ' && before2 == ':')
        || just_before == ':'
    {
        s += 0.3;
    }
    // a card's, account's or amount's words right before it, with nothing between but words (no other number, no
    // code word, no sentence end)
    let ruled_out = nots.iter().any(|(a, b)| {
        *b <= c.start
            && c.start - *b <= NOT_NEAR
            && {
                let between = text_of(lc, *b, c.start);
                !between
                    .chars()
                    .any(|ch| ch.is_ascii_digit() || ends_sentence(ch) || ch == ':')
                    && !cues.iter().any(|f| f.start >= *b && f.end <= c.start)
            }
            && *a < c.start
    });
    if ruled_out {
        s -= 6.0;
    }
    // a unit or "expired" after it
    let after = text_of(lc, c.end, (c.end + 16).min(lc.len()));
    let after_t = after.trim_start();
    let mut after_cost = 0.0;
    for (w, cost) in NOT_AFTER {
        if let Some(rest) = after_t.strip_prefix(w) {
            if !rest.chars().next().is_some_and(char::is_alphanumeric)
                || !w.chars().all(char::is_alphabetic)
            {
                after_cost = *cost;
                break;
            }
        }
    }
    s -= after_cost;
    // an amount within a couple of words before it (soft: it's usually the purchase's, with the code further on)
    let near_money = text_of(cs, c.start.saturating_sub(NOT_NEAR), c.start)
        .chars()
        .any(|ch| MONEY.contains(ch));
    if near_money && !tied {
        s -= 1.0;
    }
    // a year, not tied
    if !tied
        && c.digits == 4
        && !c.grouped
        && c.value
            .parse::<u32>()
            .is_ok_and(|y| (1900..=2100).contains(&y))
    {
        s -= 6.0;
    }
    // letters alone count only when tied ("code: QGFDAE")
    if c.letters_only && !tied_before {
        s -= 100.0;
    }
    // joined groups count only when tied or written with a dash
    if c.grouped && !tied && !text_of(cs, c.start, c.end).contains('-') {
        s -= 100.0;
    }
    (s, tied && !ruled_out && after_cost < 6.0)
}

/// The codes to offer for a text, best first: one when it's clear, up to three when it isn't, none when the text
/// isn't about a code. Each is what's copied (digits only, or letters and digits as sent).
pub fn codes(text: &str) -> Vec<String> {
    if text.trim().is_empty() || text.chars().count() > 1000 {
        return Vec::new();
    }
    let mut cs: Vec<char> = text.chars().map(plain).collect();
    let origin_text: String = cs.iter().collect();
    if let Some(c) = origin_code(&origin_text) {
        return vec![c];
    }
    blank_out(&mut cs);
    let lc: Vec<char> = cs.iter().map(|c| lower(*c)).collect();
    let cues = cues_in(&lc);
    let found = candidates(&cs);
    // no code word at all: only a number the text asks to be typed ("Enter 3391 to approve")
    if cues.is_empty() && !found.iter().any(|c| asked_for(&lc, c)) {
        return Vec::new();
    }
    let lc_text: String = lc.iter().collect();
    let strong = cues.iter().any(|f| f.weight >= 3.0);
    if !strong && PROMOS.iter().any(|p| lc_text.contains(p)) {
        return Vec::new();
    }
    let mut nots: Vec<(usize, usize)> = Vec::new();
    for n in NOT_BEFORE {
        nots.extend(find_all(&lc, n));
    }
    let mut scored: Vec<(String, f32, bool, usize)> = Vec::new();
    for c in found {
        let (s, tied) = score(&cs, &lc, &c, &cues, &nots);
        if s < AT_LEAST {
            continue;
        }
        match scored.iter_mut().find(|x| x.0 == c.value) {
            Some(x) => {
                x.1 = x.1.max(s) + 1.0;
                x.2 |= tied;
            }
            None => scored.push((c.value.clone(), s, tied, c.start)),
        }
    }
    // a number inside a longer one taken (the groups of "4821 0937" beside the two together) goes
    let all = scored.clone();
    scored.retain(|x| {
        !all.iter()
            .any(|y| y.0 != x.0 && y.0.contains(&x.0) && y.1 >= x.1)
    });
    scored.sort_by(|a, b| {
        b.1.partial_cmp(&a.1)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.3.cmp(&b.3))
    });
    let tied: Vec<&(String, f32, bool, usize)> = scored.iter().filter(|x| x.2).collect();
    if tied.len() == 1 {
        return tied.iter().map(|x| x.0.clone()).collect();
    }
    if tied.len() > 1 {
        return tied.iter().take(AT_MOST).map(|x| x.0.clone()).collect();
    }
    match (scored.first(), scored.get(1)) {
        (None, _) => Vec::new(),
        (Some(a), None) => vec![a.0.clone()],
        (Some(a), Some(b)) if a.1 - b.1 >= CLEAR_BY => vec![a.0.clone()],
        _ => scored.iter().take(AT_MOST).map(|x| x.0.clone()).collect(),
    }
}

/// The best code in a text, if there's one (the notification's Copy and the list's line).
pub fn best(text: &str) -> Option<String> {
    codes(text).into_iter().next()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn research() {
        // the research's made-up texts (and earlier ones), each with the codes it should offer
        let cases: &[(&str, &[&str])] = &[
            ("Don't share this code with anyone, including NAB. Your security code is 5172 for a funds transfer", &["5172"]), // au01-nab-transfer
            ("NetCode: 408316 to add payee J SMITH. Don't share this code. CommBank will never ask for it.", &["408316"]), // au02-netcode-payee
            ("Here is the security verification code for your bank card for your online purchase. Bank card ending in 0900. Code: 2123", &["2123"]), // au03-declan-card-purchase
            ("Your one-time passcode for a purchase of AUD 149.95 at EXAMPLE STORE on card ending 0900 is 2123. Don't share this code.", &["2123"]), // au04-card-ending-before-code
            ("2123 is your Visa Secure code for AUD 89.00 at SHOPCO using card ending 0900. Never share it.", &["2123"]), // au05-code-before-card
            ("Mastercard ID Check: use 604227 to confirm your payment of $1,204.50 to FLIGHTS R US with card ending 3318. Code expires in 5 minutes.", &["604227"]), // au06-mastercard-6digit
            ("Westpac Protect SMS Code: 582016. Never share this code, even with Westpac staff. If you didn't request it call 1300 000 000.", &["582016"]), // au07-westpac-protect
            ("ANZ: Your one-time passcode is 306712 to authorise a Pay Anyone payment of $250.00 to BSB 012-345 acct 98765432. Never share it.", &["306712"]), // au08-anz-pay-anyone
            ("Do not share this code with anyone. Your code is 771904. If you did not request this, call us on 13 22 21.", &["771904"]), // au09-scam-warning-hotline
            ("Bendigo Bank: 918240 is your code for an online purchase of $34.10 at PIZZA PLACE on 02/01/2027. Card ending 5521.", &["918240"]), // au10-bendigo-online
            ("Your Up verification code is 450913. Don't share it with anyone.", &["450913"]), // au11-up-login
            ("Verify purchase $12.00 SHOP 0900 2123", &["2123", "0900"]), // au12-same-length-no-words
            ("Your code for card 4417 is below. 8852", &["8852"]), // au13-card-word-beats-nearness
            ("Enter 3391 to approve the $500 transfer.", &["3391"]), // au14-amount-no-cents
            ("Your new card ending 7713 has been sent. Your PIN will arrive separately.", &[]), // au15-card-pin-reminder-no-code
            ("Balance alert: your account ending 2291 has an available balance of $1,034.55 as at 09:15 02/01/2027.", &[]), // au16-balance-alert
            ("Your myGov code is 583920. Don't share this code with anyone.", &["583920"]), // gov01-mygov
            ("myGov: 209117 is your sign in code. It expires in 10 minutes. Never share it.", &["209117"]), // gov02-ato-via-mygov
            ("Your parcel is ready at Parcel Locker 10234 Example St. Collection code: 417236. Collect by 6 Jan 2027.", &["417236"]), // post01-locker-collect
            ("Australia Post: your verification code to send from a Parcel Locker is 8274.", &["8274"]), // post02-locker-send
            ("Your parcel 33XYZ0012345601000931 is out for delivery today between 9:00 and 13:00.", &[]), // post03-tracking-only
            ("G-482913 is your Google verification code.", &["482913"]), // svc01-google
            ("Use 5820164 as Microsoft account security code", &["5820164"]), // svc02-microsoft-7
            ("Your Apple Account code is: 604918. Don't share it with anyone.\n\n@apple.com #604918 %apple.com", &["604918"]), // svc03-apple-origin
            ("Your login code for Example Shop.\n\n@shop.example.com #K7P2Q9", &["K7P2Q9"]), // svc04-webotp-only-line
            ("Order 55821 confirmed. Code 111111 for your other device.\n@example.com #739104", &["739104"]), // svc05-webotp-wins
            ("Your WhatsApp code: 482-913\nDon't share this code with others\n4sgLq1p5sV6", &["482913"]), // svc06-whatsapp-dash-hash
            ("SIGNAL: Your code is: 630281 Do not share this code\n\ndoDiFGKPO1r", &["630281"]), // svc07-signal-hash
            ("Login code: 48291. Do not give this code to anyone, even if they say they are from Telegram!", &["48291"]), // svc08-telegram-5
            ("123 456 is your Instagram code. Don't share it.", &["123456"]), // svc09-instagram-space
            ("FB-70315 is your Facebook confirmation code", &["70315"]), // svc10-facebook-prefix
            ("502817 is your Amazon OTP. Don't share it with anyone.", &["502817"]), // svc11-amazon
            ("PayPal: Your security code is 309264. Your code expires in 10 minutes. Please don't reply.", &["309264"]), // svc12-paypal-expiry
            ("Your Uber code is 4829. Never share this code. Reply STOP ENDALL to unsubscribe.", &["4829"]), // svc13-uber-4
            ("Your Steam account verification code: F4K9Q", &["F4K9Q"]), // svc14-steam-alnum
            ("TeamViewer verification code: QGFDAE", &["QGFDAE"]), // svc15-teamviewer-letters
            ("Your Nationwide code is 4KX7T2. It expires in 10 minutes.", &["4KX7T2"]), // svc16-nationwide-alnum
            ("Your Airbnb verification code is: 918305. Don't share this code with anyone; our employees will never ask for the code.", &["918305"]), // svc17-airbnb
            ("Your Discord security code is: 775190", &["775190"]), // svc18-discord
            ("Afterpay: Your verification code is 482019. Don't share this code. Afterpay will never call you to ask for it.", &["482019"]), // svc19-afterpay
            ("Your Telstra one-time code is 40917723. Valid for 15 mins.", &["40917723"]), // svc20-telstra-8
            ("<#> Your ExampleApp code is: 123ABC78\n\nFA+9qCX9VSu", &["123ABC78"]), // svc21-retriever-old
            ("318842 is your GitHub authentication code.\n\n@github.com #318842", &["318842"]), // svc22-github-origin
            ("QJL - 284610 is the One Time P/W (OTP) for online transaction on your card. Your eTAC is 9031.", &["284610", "9031"]), // multi01-otp-and-etac
            ("<#>551203 is OTP for your fund transfer to J DOE A/c no ending 6621, valid for 5 mins. Never share OTP. Team Example Bank 858BTD4Un5", &["551203"]), // multi02-fund-transfer-india
            ("NEVER share this code, even with bank staff or police, use 730155 to MAKE A PURCHASE of 18.0 GBP at EXAMPLE ref 2124", &["730155"]), // multi03-ms-bank-use-to
            ("Do not share this code with anyone. To complete your USD 52.10 purchase for card ending in 4417 enter this code: 882731.", &["882731"]), // multi04-us-credit-union
            ("Your previous code 112233 has expired. Your new verification code is 908172.", &["908172"]), // multi05-old-and-new
            ("7712 is your Medicare Express Plus login code", &["7712"]), // trick01-code-before-word
            ("Your backup code is 4821 0937. Keep it safe.", &["48210937"]), // trick02-split-4-4
            ("Your verification code is 603217. This code expires at 12:45 PM AEDT.", &["603217"]), // trick03-time-nearby
            ("Your code for the 2027 Member Portal is 880142.", &["880142"]), // trick04-year-is-not-code
            ("Missed call from 0412 345 678 at 10:32. Call back on 0412 345 678.", &[]), // trick05-phone-only
            ("Use discount code SAVE2027 for 20% off until 31/01/2027!", &[]), // trick06-promo
            ("Thanks! Your order 48213 is confirmed. Confirmation number 771020.", &[]), // trick07-order-confirmation
            ("Your NAB security code is 4456. We will never ask you for this code. If someone has, call 13 22 65.", &["4456"]), // trick08-scam-link-with-code
            ("Your code is 918203 for delivery to 12 Example St, Sydney NSW 2000.", &["918203"]), // trick09-postcode
            ("【支付宝】校验码4827，付款金额169.00，请勿向任何人提供您收到的短信校验码", &["4827"]), // lang01-zh-alipay-amount
            ("【示例银行】您尾号0900的卡正在进行网上支付，验证码213706，5分钟内有效。", &["213706"]), // lang02-zh-card-tail
            ("GD truc tuyen ExampleBank, ma GD 1533 ma OTP 604218 so tien 50000 VND. Tuyet doi KHONG cung cap OTP. LH 19001234", &["604218"]), // lang03-vi-transaction-ref
            ("Mã xác thực của Quý khách là 482-031, hết hạn sau 1 phút.", &["482031"]), // lang04-vi-accents
            ("رمز التحقق الخاص بك هو 583194. لا تشاركه مع أي شخص.", &["583194"]), // lang05-ar
            ("رمز التحقق: ٤٨٢٩١٣", &["482913"]), // lang06-ar-indic-digits
            ("आपका सत्यापन कोड 730916 है। इसे किसी के साथ साझा न करें।", &["730916"]), // lang07-hi
            ("ਤੁਹਾਡਾ ਤਸਦੀਕ ਕੋਡ 209481 ਹੈ। ਇਸਨੂੰ ਕਿਸੇ ਨਾਲ ਸਾਂਝਾ ਨਾ ਕਰੋ।", &["209481"]), // lang08-pa
            ("Ο κωδικός επαλήθευσης για την αγορά 45,90 € με την κάρτα που λήγει σε 3318 είναι 771204.", &["771204"]), // lang09-el-card
            ("Il tuo codice di sicurezza è: 410372. Non condividerlo con nessuno.", &["410372"]), // lang10-it
            ("Su código de verificación para la compra de 25,00 EUR con la tarjeta terminada en 0900 es 2123.", &["2123"]), // lang11-es-card
            ("Use 123 456 to sign in", &["123456"]),
            ("Your one-time PIN is 7731", &["7731"]),
            ("Login code AB12CD", &["AB12CD"]),
            ("See you at 6, bring $2500", &[]),
            ("Meet at 1234 Main St", &[]),
            ("Your code arrives in 2026", &[]),
            ("Code: call 0400 111 222", &[]),
            ("Your security code is 12.5% off", &[]),
            ("Your code: 482-913. Don't share it.", &["482913"]),
            ("Here is the security verification code for your online purchase with card ending in 0900: 2123", &["2123"]),
            ("Your 2FA code is 88 21 93", &["882193"]),
            ("Enter 12345678 to sign in. Code expires in 5 minutes", &["12345678"]),
            ("Missed call from Janet Martin at 10:30", &[]),
        ];
        let mut bad = 0;
        for (m, want) in cases {
            let got = codes(m);
            let want: Vec<String> = want.iter().map(|s| s.to_string()).collect();
            if got != want {
                bad += 1;
                println!("FAIL {:?}\n  want {:?} got {:?}", m, want, got);
            }
        }
        println!("{} cases, {} bad", cases.len(), bad);
        assert_eq!(bad, 0);
    }
}
