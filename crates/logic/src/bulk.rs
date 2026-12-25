//! Doing something to thousands at once (0.24.8; Declan, 25 Dec 2026: Talk closed when he selected all 2,500 contacts
//! and deleted them): Android's stores are written in batches of at most [`CHUNK`] rows, under Android's binder limit,
//! and the screen says how far it's got in words. The app runs the batches on a thread of its own. Plenty Core
//! 0.34.7's `plenty_shell::bulk` takes this over.

use std::ops::Range;

use plenty_shell::rows::Op;

use crate::fill;

/// At most this many rows of one of Android's stores in one write.
pub const CHUNK: usize = 400;

/// The items in batches: each batch's items together have at most `max` rows (`sizes`: each item's rows), and an
/// item is never split (one with more than `max` is a batch of its own).
pub fn batches(sizes: &[usize], max: usize) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut used = 0;
    for (i, n) in sizes.iter().enumerate() {
        if i > start && used + n > max {
            out.push(start..i);
            start = i;
            used = 0;
        }
        used += n;
    }
    if start < sizes.len() {
        out.push(start..sizes.len());
    }
    out
}

/// A count for people: "2,500" (Standard 4.9.1 §6.7b.5).
pub fn count(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// How far a delete has got: "Deleting 400 of 2,500…".
pub fn deleting(done: usize, of: usize) -> String {
    fill("talk_deleting_of", &[&count(done), &count(of)])
}

/// How many went: "Deleted 2,500" (or "Deleted 1"), and how many couldn't be when any couldn't.
pub fn deleted(gone: usize, of: usize) -> String {
    let said = fill("talk_deleted_several", &[&count(gone)]);
    if gone >= of {
        return said;
    }
    let left = of - gone;
    let key = if left == 1 {
        "talk_not_deleted_one"
    } else {
        "talk_not_deleted_many"
    };
    format!("{said}. {}", fill(key, &[&count(left)]))
}

/// How far adding has got: "Adding 400 of 2,100…".
pub fn adding(done: usize, of: usize) -> String {
    fill("talk_adding_of", &[&count(done), &count(of)])
}

/// Each contact's ops as one batch: each one's places shifted by where it starts, so each contact's rows still
/// point at its own raw contact (a contact's ops refer back to its first, place 0).
pub fn joined(each: &[Vec<Op>]) -> Vec<Op> {
    let mut out: Vec<Op> = Vec::new();
    for ops in each {
        let start = out.len();
        out.extend(ops.iter().cloned().map(|mut op| {
            for (_, place) in op.back.iter_mut() {
                *place += start;
            }
            op
        }));
    }
    out
}

/// "1 call deleted", "2,000 calls deleted".
pub fn calls_deleted(n: usize) -> String {
    if n == 1 {
        crate::w("talk_call_deleted")
    } else {
        fill("talk_calls_deleted", &[&count(n)])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thousands_go_in_batches_of_at_most_four_hundred() {
        let b = batches(&[1; 2500], CHUNK);
        assert_eq!(b.len(), 7);
        assert_eq!(b.first(), Some(&(0..400)));
        assert_eq!(b.last(), Some(&(2400..2500)));
        assert!(b.iter().all(|r| r.len() <= CHUNK));
        // contacts with two raw rows each: 200 to a batch
        let b = batches(&[2; 1000], CHUNK);
        assert_eq!(b.len(), 5);
        assert!(b.iter().all(|r| r.len() == 200));
        // an item with more rows than a batch is a batch of its own, and nothing is lost
        assert_eq!(batches(&[3, 500, 3], CHUNK), [0..1, 1..2, 2..3]);
        assert!(batches(&[], CHUNK).is_empty());
        let all: usize = batches(&[7; 999], CHUNK).iter().map(|r| r.len()).sum();
        assert_eq!(all, 999);
    }

    #[test]
    fn counts_and_words() {
        assert_eq!(count(0), "0");
        assert_eq!(count(999), "999");
        assert_eq!(count(1000), "1,000");
        assert_eq!(count(2500), "2,500");
        assert_eq!(count(1_234_567), "1,234,567");
        assert_eq!(deleting(400, 2500), "Deleting 400 of 2,500…");
        assert_eq!(deleted(2500, 2500), "Deleted 2,500");
        assert_eq!(deleted(9, 10), "Deleted 9. 1 couldn't be deleted");
        assert_eq!(deleted(10, 12), "Deleted 10. 2 couldn't be deleted");
        assert_eq!(calls_deleted(1), "1 call deleted");
        assert_eq!(calls_deleted(2000), "2,000 calls deleted");
        assert_eq!(adding(400, 2100), "Adding 400 of 2,100…");
    }

    fn one(name: &str) -> Vec<Op> {
        let back = || vec![("raw_contact_id".to_string(), 0)];
        vec![
            Op {
                op: "insert".into(),
                uri: name.into(),
                ..Op::default()
            },
            Op {
                op: "insert".into(),
                back: back(),
                ..Op::default()
            },
            Op {
                op: "insert".into(),
                back: back(),
                ..Op::default()
            },
        ]
    }

    #[test]
    fn contacts_joined_in_one_batch_each_point_at_their_own_raw_contact() {
        let all = joined(&[one("a"), one("b")]);
        assert_eq!(all.len(), 6);
        let b: Vec<Vec<usize>> = all
            .iter()
            .map(|o| o.back.iter().map(|(_, p)| *p).collect())
            .collect();
        assert_eq!(b, [vec![], vec![0], vec![0], vec![], vec![3], vec![3]]);
    }
}
