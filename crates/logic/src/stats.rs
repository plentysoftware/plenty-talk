//! Call and text statistics (T26, 0.25.6; the redesign's page 81): time on calls, texts and missed calls for the
//! week, month or year, the time on calls week by week, and the top people. Counted on this phone each time the page
//! opens (Plenty Core 0.35.2's `plenty_ui::stats`), never kept or sent anywhere. On to start (Declan, D15);
//! Settings › Calls › Statistics, or "Turn off statistics" in the page's ⋮.

use plenty_shell::rows::{Query, Row};
use plenty_ui::stats::{self, BigNumber, Moment, Period};
use serde_json::Value;
use talk::calls::Group;
use talk::records::call_type;

use crate::kept::Kept;
use crate::lists::{Item, ListPage, MenuRow};
use crate::{fill, w};

/// The list page's kind.
pub const KIND: &str = "stats";
/// Settings › Calls › Statistics (on to start).
pub const SHOWN: &str = "talk_statistics";
/// The period last chosen ("week", "month" or "year"; this phone's own).
pub const PERIOD: &str = "talk_statistics_period";
/// How many people the top few shows.
const TOP: usize = 5;
/// How many weeks the strip shows.
const WEEKS: usize = 4;

/// What's counted: each call's seconds, each text, and each missed call, with whose it was.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Counted {
    /// Calls that were talked on, by their seconds.
    pub calls: Vec<Moment>,
    /// Texts, one each.
    pub texts: Vec<Moment>,
    /// Missed calls, one each.
    pub missed: Vec<Moment>,
}

/// The texts sent and received in the last year (only their dates and numbers).
pub fn texts_query(now: i64) -> Query {
    let from = (now - Period::Year.length()).to_string();
    Query::new(plenty_shell::texting::address::SMS)
        .filter("date >= ?", &[from.as_str()])
        .columns(&["address", "date"])
        .max(50_000)
}

fn text_of(r: &Row, k: &str) -> String {
    match r.get(k) {
        Some(Value::String(x)) => x.clone(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

/// Counts the call log and the texts' rows, each named by `name` (a number nobody's saved stays its number).
pub fn count(groups: &[Group], texts: &[Row], name: &dyn Fn(&str) -> Option<String>) -> Counted {
    let who = |n: &str| name(n).unwrap_or_else(|| talk::numbers::format_au(n));
    let mut c = Counted::default();
    for call in groups.iter().flat_map(|g| g.calls.iter()) {
        if call.kind == call_type::MISSED {
            c.missed.push(Moment {
                at: call.start,
                amount: 1.0,
                who: who(&call.number),
            });
        } else if call.duration > 0 {
            c.calls.push(Moment {
                at: call.start,
                amount: call.duration as f64,
                who: who(&call.number),
            });
        }
    }
    for r in texts {
        let at = text_of(r, "date").trim().parse::<i64>().unwrap_or(0);
        if at > 0 {
            c.texts.push(Moment {
                at,
                amount: 1.0,
                who: who(&text_of(r, "address")),
            });
        }
    }
    c
}

/// The period last chosen (the week to start).
pub fn period(k: &Kept) -> Period {
    match k.text(PERIOD).as_str() {
        "month" => Period::Month,
        "year" => Period::Year,
        _ => Period::Week,
    }
}

/// A period's name as kept.
pub fn period_key(p: Period) -> &'static str {
    match p {
        Period::Week => "week",
        Period::Month => "month",
        Period::Year => "year",
    }
}

fn secs(amount: f64) -> u64 {
    if amount > 0.0 {
        amount.round() as u64
    } else {
        0
    }
}

/// The three big numbers: time on calls, texts and missed calls in the period.
pub fn numbers(c: &Counted, p: Period, now: i64) -> Vec<BigNumber> {
    vec![
        BigNumber {
            value: stats::duration_words(secs(stats::total(&c.calls, p, now))),
            label: w("talk_stats_on_calls"),
        },
        BigNumber {
            value: stats::count_words(secs(stats::total(&c.texts, p, now))),
            label: w("talk_stats_texts"),
        },
        BigNumber {
            value: stats::count_words(secs(stats::total(&c.missed, p, now))),
            label: w("talk_stats_missed"),
        },
    ]
}

/// The time on calls, week by week (oldest first), with the strip in words.
pub fn weeks(c: &Counted, now: i64, offset: i64) -> (Vec<stats::WeekBar>, String) {
    let bars = stats::weeks(&c.calls, now, offset, WEEKS);
    let spoken = stats::weeks_spoken(&w("talk_stats_by_week"), &bars, |a| {
        stats::duration_words(secs(a))
    });
    (bars, spoken)
}

/// The page under the numbers: the top people on calls and in texts, and the ⋮ (the periods and Turn off).
pub fn page(c: &Counted, p: Period, now: i64) -> ListPage {
    let mut items = Vec::new();
    for (i, r) in stats::top(&c.calls, p, now, TOP).into_iter().enumerate() {
        items.push(Item {
            head: if i == 0 {
                w("talk_stats_top_calls")
            } else {
                String::new()
            },
            title: r.who,
            line: stats::duration_words(secs(r.amount)),
            ..Item::default()
        });
    }
    for (i, r) in stats::top(&c.texts, p, now, TOP).into_iter().enumerate() {
        items.push(Item {
            head: if i == 0 {
                w("talk_stats_top_texts")
            } else {
                String::new()
            },
            title: r.who,
            line: fill(
                "talk_stats_texts_count",
                &[&stats::count_words(secs(r.amount))],
            ),
            ..Item::default()
        });
    }
    let mut menu: Vec<MenuRow> = Period::ALL
        .iter()
        .filter(|x| **x != p)
        .map(|x| MenuRow {
            title: x.name(),
            act: format!("stats_period:{}", period_key(*x)),
            danger: false,
        })
        .collect();
    menu.push(MenuRow {
        title: w("talk_stats_turn_off"),
        act: "stats_off".into(),
        danger: false,
    });
    ListPage {
        kind: KIND.into(),
        title: fill("talk_stats_title_period", &[&p.name()]),
        empty: w("talk_stats_empty"),
        note: w("talk_stats_note"),
        items,
        menu,
        ..ListPage::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(number: &str, kind: i64, start: i64, duration: i64) -> talk::calls::Row {
        talk::calls::Row {
            id: start.to_string(),
            number: number.into(),
            kind,
            start,
            duration,
            ..talk::calls::Row::default()
        }
    }

    #[test]
    fn calls_and_texts_are_counted_on_the_phone() {
        let now = 1_798_329_600_000;
        let groups = vec![Group {
            calls: vec![
                call("0491570110", call_type::OUTGOING, now - 3_600_000, 600),
                call("0491570110", call_type::MISSED, now - 7_200_000, 0),
                call(
                    "0491570156",
                    call_type::INCOMING,
                    now - 40 * 86_400_000,
                    120,
                ),
            ],
        }];
        let mut text = Row::new();
        text.insert("address".into(), Value::String("0491570110".into()));
        text.insert("date".into(), Value::Number((now - 1000).into()));
        let names = |n: &str| (n == "0491570110").then(|| "Ava".to_string());
        let c = count(&groups, &[text], &names);
        assert_eq!(c.calls.len(), 2);
        assert_eq!(c.missed.len(), 1);
        assert_eq!(c.texts.len(), 1);
        let week = numbers(&c, Period::Week, now);
        assert_eq!(week[0].value, "10 min");
        assert_eq!(week[1].value, "1");
        assert_eq!(week[2].value, "1");
        let page = page(&c, Period::Week, now);
        assert_eq!(page.kind, KIND);
        assert_eq!(page.items.first().map(|i| i.title.as_str()), Some("Ava"));
        assert!(page.menu.iter().any(|m| m.act == "stats_off"));
        assert!(!page.menu.iter().any(|m| m.act == "stats_period:week"));
        // a year holds the older call too
        assert_eq!(numbers(&c, Period::Year, now)[0].value, "12 min");
    }
}
