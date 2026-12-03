use hearthex_core::{Action, ActionKind, CardId, Color, Phase, SpaceId, TokenKind};
use std::collections::BTreeSet;

#[test]
fn the_action_space_has_124_actions() {
    assert_eq!(Action::COUNT, 124);
}

#[test]
fn every_number_below_count_is_one_action_and_maps_back_to_itself() {
    for index in 0..Action::COUNT {
        let action = Action::from_index(index).unwrap_or_else(|| panic!("no action {index}"));
        assert_eq!(action.index(), index);
    }
}

#[test]
fn numbers_at_or_above_count_are_not_actions() {
    assert_eq!(Action::from_index(Action::COUNT), None);
    assert_eq!(Action::from_index(usize::MAX), None);
}

/// Trained bots depend on these exact numbers. If this test fails, the numbering
/// changed and every bot needs retraining: ask Kushal before changing the test.
#[test]
fn the_numbering_is_fixed() {
    let space = |i| SpaceId::new(i).unwrap();
    let card = |n| CardId::new(n).unwrap();
    let fixed = [
        (0, Action::Space(space(0))),
        (18, Action::Space(space(18))),
        (19, Action::Pull),
        (20, Action::Done),
        (21, Action::SpendCoin),
        (22, Action::Fire(Color::Yellow)),
        (23, Action::Fire(Color::Sky)),
        (24, Action::Fire(Color::Red)),
        (25, Action::Fire(Color::Navy)),
        (26, Action::Fire(Color::Purple)),
        (27, Action::Fire(Color::Green)),
        (28, Action::PickToken(TokenKind::solid(Color::Yellow))),
        (33, Action::PickToken(TokenKind::solid(Color::Green))),
        (34, Action::PickToken(TokenKind::hybrid(0).unwrap())),
        (39, Action::PickToken(TokenKind::hybrid(5).unwrap())),
        (40, Action::ScoreCard(card(1))),
        (81, Action::ScoreCard(card(42))),
        (82, Action::BottomCard(card(1))),
        (123, Action::BottomCard(card(42))),
    ];
    for (index, action) in fixed {
        assert_eq!(action.index(), index, "{action:?}");
        assert_eq!(Action::from_index(index), Some(action));
    }
}

#[test]
fn ids_reject_values_outside_the_data_files() {
    assert_eq!(SpaceId::new(19), None);
    assert_eq!(CardId::new(0), None);
    assert_eq!(CardId::new(43), None);
    assert_eq!(TokenKind::hybrid(6), None);
    assert_eq!(TokenKind::from_index(12), None);
    assert_eq!(Color::from_index(6), None);
}

#[test]
fn every_action_kind_is_offered_by_some_phase() {
    let offered: BTreeSet<String> = Phase::ALL
        .iter()
        .flat_map(|phase| phase.action_kinds())
        .map(|kind| format!("{kind:?}"))
        .collect();
    let all: BTreeSet<String> = (0..Action::COUNT)
        .map(|index| format!("{:?}", Action::from_index(index).unwrap().kind()))
        .collect();
    assert_eq!(offered, all);
}

#[test]
fn a_coin_can_be_spent_in_every_phase_before_refresh_except_while_bottoming() {
    for phase in Phase::ALL {
        let offers_coin = phase.action_kinds().contains(&ActionKind::SpendCoin);
        let expected = !matches!(phase, Phase::Bottom | Phase::GameOver);
        assert_eq!(offers_coin, expected, "{phase:?}");
    }
}
