//! Every phase has a question and every action has a description.
//!
//! The functions behind these match on `Phase` and `Action` with no catch-all arm, so a new
//! variant in the engine stops this crate compiling until it is described. These tests check
//! the other half: that every combination gives usable text and never panics.

use hearthex_cli::{describe, prompt};
use hearthex_core::{new_game, Action, ActionKind, Observation, Phase, Player, SpaceId};
use std::collections::HashSet;

fn base() -> Observation {
    new_game(1).observation(Player::One)
}

fn in_phase(phase: Phase) -> Observation {
    Observation { phase, ..base() }
}

#[test]
fn there_are_18_phases_and_124_actions() {
    assert_eq!(Phase::ALL.len(), 18);
    assert_eq!(Action::COUNT, 124);
}

#[test]
fn every_phase_has_a_question_and_no_two_are_the_same() {
    let mut seen = HashSet::new();
    for phase in Phase::ALL {
        let text = prompt(&in_phase(phase));
        assert!(text.trim().len() > 10, "{phase:?}: {text:?}");
        assert!(!text.contains('\n'), "{phase:?}: a prompt is one line");
        assert!(text.chars().count() <= 100, "{phase:?}: {text}");
        assert!(
            seen.insert(text.clone()),
            "{phase:?} repeats another prompt: {text}"
        );
    }
}

#[test]
fn prompts_cope_with_every_phase_when_no_context_is_set() {
    // The context a prompt mentions (the firing space, the source, the held token) may be
    // missing in a malformed observation. It must still say something.
    for phase in Phase::ALL {
        let obs = Observation {
            phase,
            firing_space: None,
            source: None,
            navy_moved: None,
            ..base()
        };
        assert!(!prompt(&obs).is_empty());
    }
}

#[test]
fn prompts_name_the_spaces_they_talk_about() {
    let space = SpaceId::new(9).unwrap();
    let obs = Observation {
        phase: Phase::RedDestination,
        source: Some(space),
        ..base()
    };
    // Space 9 is (0,0) in data/board.toml.
    assert!(prompt(&obs).contains("0,0"), "{}", prompt(&obs));
}

#[test]
fn every_action_has_a_description_in_every_phase() {
    for phase in Phase::ALL {
        let obs = in_phase(phase);
        let mut seen = HashSet::new();
        for index in 0..Action::COUNT {
            let action = Action::from_index(index).unwrap();
            let text = describe(action, &obs);
            assert!(!text.trim().is_empty(), "{phase:?} {action:?}");
            assert!(!text.contains('\n'), "{phase:?} {action:?}");
            assert!(
                seen.insert(text.clone()),
                "{phase:?}: {action:?} reads the same as another action: {text}"
            );
        }
    }
}

#[test]
fn every_kind_of_action_is_covered() {
    let kinds: HashSet<ActionKind> = (0..Action::COUNT)
        .map(|i| Action::from_index(i).unwrap().kind())
        .collect();
    assert_eq!(kinds.len(), 8);
}
