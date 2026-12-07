//! Text of the poll embed: who chose what.

use crate::models::{Poll, OTHER_BUTTONS};

/// Title of the poll embed.
pub const EMBED_TITLE: &str = "A quoi allez vous jouer ?";

/// One embed line, before voter ids are resolved to names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SummaryLine {
    /// Bold label, prefixed by the emoji for other buttons.
    pub label: String,
    /// Voters, in voting order.
    pub voter_ids: Vec<u64>,
}

/// Lines for the other buttons then the games that received at least one vote.
pub fn summary_lines(poll: &Poll) -> Vec<SummaryLine> {
    let others = OTHER_BUTTONS.iter().map(|button| {
        (
            format!("{} **{}**", button.emoji, button.long_name),
            poll.voters(button.key),
        )
    });
    let games = poll
        .games
        .iter()
        .map(|game| (format!(" **{}**", game.long_name), poll.voters(&game.key)));

    others
        .chain(games)
        .filter(|(_, voters)| !voters.is_empty())
        .map(|(label, voters)| SummaryLine {
            label,
            voter_ids: voters.to_vec(),
        })
        .collect()
}

/// Formats a line as `label : name1, name2` with names sorted.
pub fn format_line(label: &str, names: &[String]) -> String {
    let mut sorted = names.to_vec();
    sorted.sort();
    format!("{label} : {}", sorted.join(", "))
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::models::PollGame;

    #[test]
    fn only_voted_elements_are_listed_others_first() {
        let poll = Poll {
            channel_id: 1,
            guild_id: 1,
            games: vec![
                PollGame {
                    key: "saga".to_owned(),
                    short_name: "Saga".to_owned(),
                    long_name: "Saga".to_owned(),
                    votes_score: 0.0,
                    added_at: None,
                },
                PollGame {
                    key: "dune".to_owned(),
                    short_name: "Dune".to_owned(),
                    long_name: "Dune".to_owned(),
                    votes_score: 0.0,
                    added_at: None,
                },
            ],
            votes: HashMap::from([
                ("dune".to_owned(), vec![2, 1]),
                ("away".to_owned(), vec![3]),
                ("saga".to_owned(), vec![]),
            ]),
        };
        let lines = summary_lines(&poll);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].label, "⛱️ **Absent**");
        assert_eq!(lines[1].label, " **Dune**");
        assert_eq!(lines[1].voter_ids, vec![2, 1]);
    }

    #[test]
    fn names_are_sorted() {
        let names = vec!["Zoé".to_owned(), "Alice".to_owned()];
        assert_eq!(format_line(" **Dune**", &names), " **Dune** : Alice, Zoé");
    }
}
