//! The one line that says what the player is being asked.

use crate::text::{a_kind, coord_or_unknown, kind_list, kind_name, top_kind, top_name};
use hearthex_core::{components, HeldTokens, Observation, Phase};

/// The question for the phase in `obs`, in one line. Every phase has one: the `match` has no
/// catch-all arm, so a new phase in the engine does not compile until it is written here.
pub fn prompt(obs: &Observation) -> String {
    let firing = coord_or_unknown(obs.firing_space);
    let source = coord_or_unknown(obs.source);
    let moving = top_name(obs, obs.source);
    match obs.phase {
        Phase::TurnStart => "Start of your turn. Pull a token from the bag?".to_string(),
        Phase::Place => place_prompt(obs),
        Phase::AfterPlace => {
            let placed = obs.firing_space.and_then(|s| top_kind(obs, s));
            let name = placed.map_or_else(|| "token".to_string(), kind_name);
            let hybrid = placed.is_some_and(|k| k.colors().len() == 2);
            let pick = if hybrid { " Pick which ability." } else { "" };
            format!("Fire the {name} you placed on {firing}?{pick}")
        }
        Phase::SkyPick => match &obs.held {
            HeldTokens::Seen(kinds) => format!(
                "Sky pulled 3: {}. Keep one to place; 2 go back in the bag.",
                kind_list(kinds)
            ),
            HeldTokens::Hidden(_) => "Sky pulled 3 tokens. Keep one to place.".to_string(),
        },
        Phase::RedSource => format!("Red on {firing}: pick an adjacent token to move."),
        Phase::RedDestination => {
            format!("Red: where does the {moving} from {source} go? Any space with room.")
        }
        Phase::NavyFirstSource => {
            format!("Navy on {firing}: pick an adjacent token to move 1 space.")
        }
        Phase::NavyFirstDestination => {
            format!("Navy, first move: which neighbour does the {moving} from {source} go to?")
        }
        Phase::NavySecondSource => {
            "Navy: pick a second adjacent token to move 1 space, or stop here.".to_string()
        }
        Phase::NavySecondDestination => {
            format!("Navy, second move: which neighbour does the {moving} from {source} go to?")
        }
        Phase::PurpleFirst => {
            "Purple: pick the first token to swap (any occupied space).".to_string()
        }
        Phase::PurpleSecond => {
            format!("Purple: swap the {moving} on {source} with which other token?")
        }
        Phase::GreenTarget => format!("Green on {firing}: pick an adjacent token to fire."),
        Phase::GreenAbility => {
            let name = top_name(obs, obs.firing_space);
            format!("Green fired the {name} on {firing}. Which of its two abilities does it use?")
        }
        Phase::Bottom => {
            let extra = obs.hand.len().saturating_sub(components().hand_size);
            format!(
                "Your hand holds {} cards. Put {extra} on the bottom of the deck (the first you pick is drawn first).",
                obs.hand.len()
            )
        }
        Phase::Score => {
            "Score a goal card that matches the board, or finish and end your turn.".to_string()
        }
        Phase::LastChance => {
            "Last chance: score any matching card or spend a coin, then finish. The game ends."
                .to_string()
        }
        Phase::GameOver => "The game is over.".to_string(),
    }
}

fn place_prompt(obs: &Observation) -> String {
    let held = match &obs.held {
        HeldTokens::Seen(kinds) => kinds.first().copied(),
        HeldTokens::Hidden(_) => None,
    };
    match (held, obs.placing_kept_sky_token) {
        (Some(kind), true) => format!(
            "You kept {}. Where do you place it? (A token kept by a Sky does not fire.)",
            a_kind(kind)
        ),
        (Some(kind), false) => format!("You pulled {}. Where do you place it?", a_kind(kind)),
        (None, _) => "Where do you place the token?".to_string(),
    }
}
