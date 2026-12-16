//! While a call is on (Declan, 16 December 2026): the app stays usable, with a call bar pinned on top of every
//! screen, and the app's own call shortcuts never start a second call without asking.

/// A call's state, as the phone's in-call service reports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// Ringing here.
    Ringing,
    /// Being dialled.
    Dialling,
    /// Talking.
    Active,
    /// On hold.
    Holding,
    /// Ended (about to go).
    Ended,
}

/// A call the phone has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    /// The in-call service's id for it.
    pub id: String,
    /// The number ("" when hidden).
    pub number: String,
    /// The contact's name, if known.
    pub name: Option<String>,
    /// Its state.
    pub state: State,
    /// When it was answered or connected (ms), for the running time.
    pub connected_at: Option<i64>,
}

/// What the call bar shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bar {
    /// The call it's for.
    pub call: String,
    /// The name or number.
    pub title: String,
    /// The running time ("4:07", "1:02:03"), or `None` while dialling.
    pub time: Option<String>,
    /// Another call is on hold.
    pub others: usize,
}

/// The running time as minutes and seconds, or hours, minutes and seconds.
pub fn running(ms: i64) -> String {
    let s = ms.max(0) / 1000;
    let (h, m, sec) = (s / 3600, (s / 60) % 60, s % 60);
    if h > 0 {
        format!("{h}:{m:02}:{sec:02}")
    } else {
        format!("{m}:{sec:02}")
    }
}

/// What the main screens do while there are calls: `None` when there's no call; the full ringing screen comes
/// first (an incoming call still shows full screen).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Show {
    /// No call: nothing extra.
    Nothing,
    /// A call is ringing: the ringing screen.
    Ringing(String),
    /// A call is on: the bar over the app.
    Bar(Bar),
}

/// What to show now.
pub fn show(calls: &[Call], now: i64) -> Show {
    if let Some(r) = calls.iter().find(|c| c.state == State::Ringing) {
        return Show::Ringing(r.id.clone());
    }
    let live: Vec<&Call> = calls.iter().filter(|c| c.state != State::Ended).collect();
    let main = live
        .iter()
        .find(|c| c.state == State::Active)
        .or_else(|| live.iter().find(|c| c.state == State::Dialling))
        .or_else(|| live.first());
    let Some(c) = main else {
        return Show::Nothing;
    };
    let title = c
        .name
        .clone()
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| c.number.clone());
    Show::Bar(Bar {
        call: c.id.clone(),
        title,
        time: c.connected_at.map(|t| running(now - t)),
        others: live.len().saturating_sub(1),
    })
}

/// What a call shortcut in the app (a number in a text, Call on a contact, call back, the dialpad) does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Dial {
    /// No call on: call straight away (after "Ask before calling", if on).
    Now,
    /// Already on a call with this number: open the call screen.
    OpenCall(String),
    /// On another call: ask Add call, Swap or Cancel.
    Ask,
}

/// Decides what calling `number` does now (never a second call without asking).
pub fn dial(calls: &[Call], number: &str) -> Dial {
    let live: Vec<&Call> = calls.iter().filter(|c| c.state != State::Ended).collect();
    if live.is_empty() {
        return Dial::Now;
    }
    if let Some(same) = live
        .iter()
        .find(|c| crate::numbers::same(&c.number, number))
    {
        return Dial::OpenCall(same.id.clone());
    }
    Dial::Ask
}

/// The person's answer to the question.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    /// Keep the call going and call them too (the first goes on hold, as Android does for Add call).
    AddCall,
    /// Put the call on hold and call them (the same, said plainly; End stays on the bar).
    Swap,
    /// Do nothing.
    Cancel,
}

/// What the shell is asked to do for a choice: hold the current call first, then place the new one.
pub fn act(choice: Choice) -> (bool, bool) {
    match choice {
        Choice::AddCall => (false, true),
        Choice::Swap => (true, true),
        Choice::Cancel => (false, false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(id: &str, number: &str, state: State, at: Option<i64>) -> Call {
        Call {
            id: id.into(),
            number: number.into(),
            name: None,
            state,
            connected_at: at,
        }
    }

    #[test]
    fn the_bar() {
        assert_eq!(show(&[], 0), Show::Nothing);
        let on = [call("a", "0400 111 222", State::Active, Some(1_000))];
        assert_eq!(
            show(&on, 248_000),
            Show::Bar(Bar {
                call: "a".into(),
                title: "0400 111 222".into(),
                time: Some("4:07".into()),
                others: 0
            })
        );
        // ringing always shows the full screen
        let ring = [
            on[0].clone(),
            call("b", "0400 333 444", State::Ringing, None),
        ];
        assert_eq!(show(&ring, 0), Show::Ringing("b".into()));
        assert_eq!(running(3_723_000), "1:02:03");
        let mut named = on[0].clone();
        named.name = Some("Sam".into());
        let held = [named, call("c", "1", State::Holding, Some(0))];
        assert!(
            matches!(show(&held, 2000), Show::Bar(Bar { ref title, others: 1, .. }) if title == "Sam")
        );
    }

    #[test]
    fn never_a_second_call_without_asking() {
        assert_eq!(dial(&[], "0400"), Dial::Now);
        let on = [call("a", "0400 111 222", State::Active, Some(0))];
        assert_eq!(dial(&on, "+61 400 111 222"), Dial::OpenCall("a".into()));
        assert_eq!(dial(&on, "0400 333 444"), Dial::Ask);
        let ended = [call("a", "0400 111 222", State::Ended, Some(0))];
        assert_eq!(dial(&ended, "0400 333 444"), Dial::Now);
        assert_eq!(act(Choice::Swap), (true, true));
        assert_eq!(act(Choice::Cancel), (false, false));
    }
}
