//! One plain sentence for each action, so the player can follow what happened.
//!
//! Both observations are the human's. A sentence about the bot is built only from what the human
//! could see anyway, so it never names the bot's hand or the tokens a bot's Sky left unchosen.

use crate::text::{
    a_kind, card_points, cards, color_name, coord, kind_list, kind_name, top_kind, top_name,
};
use hearthex_core::{Action, CardId, HeldTokens, Observation, Phase, Player, SpaceId};

/// What `actor` just did, as a sentence. `before` and `after` are the human's observations on
/// either side of the action. `None` for the first half of a two-part choice (the token to
/// move, the first token to swap): the second half tells the whole story.
pub fn narrate(
    actor: Player,
    action: Action,
    before: &Observation,
    after: &Observation,
) -> Option<String> {
    let me = actor == before.viewer;
    let who = if me { "You" } else { "Bot" };
    // "You pull", "Bot pulls".
    let does = |verb: &str| {
        if me {
            verb.to_string()
        } else if ["ch", "sh", "s", "x"].iter().any(|end| verb.ends_with(end)) {
            format!("{verb}es")
        } else {
            format!("{verb}s")
        }
    };

    let text = match (before.phase, action) {
        (_, Action::Pull) => {
            let token = held_kinds(after)
                .first()
                .map_or_else(|| "a token".to_string(), |&kind| a_kind(kind));
            format!("{who} {} {token} from the bag.", does("pull"))
        }
        (Phase::Place, Action::Space(space)) => {
            let token = held_kinds(before)
                .first()
                .map_or_else(|| "a token".to_string(), |&kind| a_kind(kind));
            format!("{who} {} {token} on {}.", does("place"), coord(space))
        }
        (Phase::AfterPlace, Action::Fire(color)) => {
            let placed = before.firing_space.and_then(|s| top_kind(before, s));
            let name = placed.map_or_else(|| "token".to_string(), kind_name);
            let hybrid = placed.is_some_and(|k| k.colors().len() == 2);
            let as_color = if hybrid {
                format!(" as {}", color_name(color))
            } else {
                String::new()
            };
            format!(
                "{who} {} the {name}{as_color}{}.",
                does("fire"),
                pulled_clause(after)
            )
        }
        (Phase::AfterPlace, Action::Done) => {
            if me {
                "You don't fire.".to_string()
            } else {
                "Bot doesn't fire.".to_string()
            }
        }
        (Phase::SkyPick, Action::PickToken(kind)) => {
            if me {
                format!(
                    "You keep the {} and return 2 tokens to the bag.",
                    kind_name(kind)
                )
            } else {
                "Bot keeps one of the 3 and returns the other 2 to the bag.".to_string()
            }
        }
        (
            Phase::RedSource
            | Phase::NavyFirstSource
            | Phase::NavySecondSource
            | Phase::PurpleFirst,
            Action::Space(_),
        ) => return None,
        (
            Phase::RedDestination | Phase::NavyFirstDestination | Phase::NavySecondDestination,
            Action::Space(destination),
        ) => {
            let name = top_name(before, before.source);
            format!(
                "{who} {} the {name} from {} to {}.",
                does("move"),
                coord_of(before.source),
                coord(destination)
            )
        }
        (Phase::PurpleSecond, Action::Space(second)) => format!(
            "{who} {} the {} on {} with the {} on {}.",
            does("swap"),
            top_name(before, before.source),
            coord_of(before.source),
            top_name(before, Some(second)),
            coord(second)
        ),
        (Phase::GreenTarget, Action::Space(target)) => format!(
            "{who} {} the {} on {} (Green).",
            does("fire"),
            top_name(before, Some(target)),
            coord(target)
        ),
        (Phase::GreenAbility, Action::Fire(color)) => format!(
            "{who} {} its {} ability{}.",
            does("use"),
            color_name(color),
            pulled_clause(after)
        ),
        (Phase::NavySecondSource, Action::Done) => {
            format!("{who} {} after one move.", does("stop"))
        }
        (_, Action::ScoreCard(card)) => format!(
            "{who} {} card #{} for {} points.",
            does("score"),
            card.number(),
            card_points(card)
        ),
        (Phase::Score, Action::Done) => {
            format!(
                "{who} {} {} turn{}",
                does("end"),
                if me { "your" } else { "its" },
                draw_clause(actor, before, after)
            )
        }
        (Phase::LastChance, Action::Done) => {
            format!("{who} {} the last chance.", does("finish"))
        }
        (_, Action::SpendCoin) => {
            let drawn =
                after.hand_sizes[actor.index()].saturating_sub(before.hand_sizes[actor.index()]);
            if me {
                let new = new_cards(before, after);
                format!("You spend a coin and draw {}.", card_ids(&new))
            } else {
                format!("Bot spends a coin and draws {}.", cards(drawn))
            }
        }
        (Phase::Bottom, Action::BottomCard(card)) => {
            if me {
                format!("You put card #{} on the bottom of the deck.", card.number())
            } else {
                "Bot puts a card on the bottom of the deck.".to_string()
            }
        }
        (_, Action::Space(space)) => format!("{who} {} {}.", does("choose"), coord(space)),
        (_, Action::Fire(color)) => format!("{who} {} {}.", does("fire"), color_name(color)),
        (_, Action::PickToken(_)) => format!("{who} {} a token.", does("pick")),
        (_, Action::BottomCard(_)) => {
            format!("{who} {} a card on the bottom of the deck.", does("put"))
        }
        (_, Action::Done) => format!("{who} {} done.", does("say")),
    };
    Some(text)
}

fn coord_of(space: Option<SpaceId>) -> String {
    crate::text::coord_or_unknown(space)
}

fn held_kinds(obs: &Observation) -> Vec<hearthex_core::TokenKind> {
    match &obs.held {
        HeldTokens::Seen(kinds) => kinds.clone(),
        HeldTokens::Hidden(_) => Vec::new(),
    }
}

/// `, pulling a Navy` after a Yellow fires, `, pulling 3 tokens` after a bot's Sky.
fn pulled_clause(after: &Observation) -> String {
    match &after.held {
        HeldTokens::Hidden(count) => format!(", pulling {count} tokens"),
        HeldTokens::Seen(kinds) => match kinds.as_slice() {
            [] => String::new(),
            [one] => format!(", pulling {}", a_kind(*one)),
            many => format!(", pulling {}", kind_list(many)),
        },
    }
}

/// The cards in `after`'s hand that `before` did not have.
fn new_cards(before: &Observation, after: &Observation) -> Vec<CardId> {
    after
        .hand
        .iter()
        .copied()
        .filter(|card| !before.hand.contains(card))
        .collect()
}

/// `card #5`, `cards #5 and #9`.
fn card_ids(cards: &[CardId]) -> String {
    let ids: Vec<String> = cards.iter().map(|c| format!("#{}", c.number())).collect();
    match ids.as_slice() {
        [] => "no cards".to_string(),
        [one] => format!("card {one}"),
        [first, second] => format!("cards {first} and {second}"),
        many => format!("cards {}", many.join(", ")),
    }
}

/// What REFRESH drew after the turn ended: `.` or `, and draw cards #5 and #9.`
fn draw_clause(actor: Player, before: &Observation, after: &Observation) -> String {
    let me = actor == before.viewer;
    let drawn = after.hand_sizes[actor.index()].saturating_sub(before.hand_sizes[actor.index()]);
    if drawn == 0 {
        return ".".to_string();
    }
    if me {
        format!(" and draw {}.", card_ids(&new_cards(before, after)))
    } else {
        format!(" and draws {}.", cards(drawn))
    }
}
