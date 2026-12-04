//! `GameState::with_hidden_reshuffled(viewer, seed)`: the same game as the viewer sees it, with
//! everything hidden from the viewer dealt again from the seed (`RULES.md` §8, law L17).
//!
//! Each test starts from a game or a hand-made position. The whole-game property, over every state
//! of random games, is in `tests/random_games.rs`.

mod common;
#[path = "common/lcg.rs"]
mod lcg;
#[path = "common/sketch.rs"]
mod sketch;

use common::laws::check_all;
use hearthex_core::{
    Action, CardId, GameState, HeldTokens, Phase, Player, Position, SpaceId, TokenId, SPACE_COUNT,
};
use lcg::Lcg;
use sketch::{apply_all, at, card, solid};
use Player::{One, Two};

const SEEDS: u64 = 40;

fn cards(numbers: &[usize]) -> Vec<CardId> {
    numbers.iter().map(|&n| card(n)).collect()
}

/// A game after `actions` uniformly random actions.
fn midgame(seed: u64, actions: usize) -> GameState {
    let mut state = GameState::new(seed);
    let mut rng = Lcg(seed ^ 0x5eed);
    for _ in 0..actions {
        let legal = state.legal_actions();
        let action = legal[rng.below(legal.len() as u64) as usize];
        state.apply(action).unwrap();
    }
    state
}

fn sorted<T: Ord + Copy>(items: &[T]) -> Vec<T> {
    let mut items = items.to_vec();
    items.sort();
    items
}

fn board_of(state: &GameState) -> Vec<Vec<TokenId>> {
    (0..SPACE_COUNT)
        .map(|i| state.stack(SpaceId::new(i).unwrap()).tokens().to_vec())
        .collect()
}

/// Player One has placed a Sky on the centre and fired it: three tokens are in hand, to pick from.
fn sky_pick(seed: u64) -> GameState {
    let mut state = Position::new()
        .phase(Phase::Place)
        .held(solid(hearthex_core::Color::Sky))
        .hand(One, &cards(&[1, 2]))
        .hand(Two, &cards(&[3, 4]))
        .seed(seed)
        .build()
        .unwrap();
    apply_all(
        &mut state,
        &[
            Action::Space(at(0, 0)),
            Action::Fire(hearthex_core::Color::Sky),
        ],
    );
    state
}

#[test]
fn the_viewer_sees_exactly_what_they_saw_and_the_conservation_laws_still_hold() {
    for game in 0..8 {
        let state = midgame(game, 30 + 7 * game as usize);
        for viewer in Player::ALL {
            let before = state.observation(viewer);
            for seed in 0..SEEDS {
                let again = state.with_hidden_reshuffled(viewer, seed);
                assert_eq!(
                    again.observation(viewer),
                    before,
                    "game {game}, seed {seed}"
                );
                check_all(&again);
            }
        }
    }
}

#[test]
fn what_both_players_can_see_is_untouched() {
    let state = midgame(3, 60);
    for viewer in Player::ALL {
        let again = state.with_hidden_reshuffled(viewer, 17);
        assert_eq!(board_of(&again), board_of(&state));
        assert_eq!(again.extras(), state.extras());
        assert_eq!(sorted(again.bag()), sorted(state.bag()));
        assert_eq!(again.bag().len(), state.bag().len());
        for player in Player::ALL {
            assert_eq!(again.scored(player), state.scored(player));
            assert_eq!(again.coins(player), state.coins(player));
            assert_eq!(again.coins_spent(player), state.coins_spent(player));
            assert_eq!(again.hand(player).len(), state.hand(player).len());
            assert_eq!(again.bottomed(player), state.bottomed(player));
        }
        assert_eq!(again.deck().len(), state.deck().len());
        assert_eq!(
            (again.to_move(), again.phase(), again.first_player()),
            (state.to_move(), state.phase(), state.first_player())
        );
        assert_eq!(again.end_triggered(), state.end_triggered());
        assert_eq!(again.fired_this_turn(), state.fired_this_turn());
        assert_eq!(again.firing(), state.firing());
        assert_eq!(again.source(), state.source());
        if state.to_move() == viewer {
            assert_eq!(again.legal_actions(), state.legal_actions());
        }
    }
}

#[test]
fn the_viewers_own_hand_never_moves() {
    for game in 0..6 {
        let state = midgame(game, 25);
        for viewer in Player::ALL {
            for seed in 0..SEEDS {
                let again = state.with_hidden_reshuffled(viewer, seed);
                assert_eq!(again.hand(viewer), state.hand(viewer));
            }
        }
    }
}

#[test]
fn the_opponents_hand_and_the_deck_are_pooled_and_dealt_again() {
    let state = midgame(2, 20);
    for viewer in Player::ALL {
        let opponent = viewer.other();
        let (mut hand_changed, mut deck_changed) = (0, 0);
        for seed in 0..SEEDS {
            let again = state.with_hidden_reshuffled(viewer, seed);
            let pool = |s: &GameState| {
                let mut pool = s.hand(opponent).to_vec();
                pool.extend_from_slice(s.deck());
                sorted(&pool)
            };
            assert_eq!(pool(&again), pool(&state), "the same cards, dealt again");
            assert_eq!(again.hand(opponent).len(), state.hand(opponent).len());
            assert_eq!(again.deck().len(), state.deck().len());
            hand_changed += usize::from(again.hand(opponent) != state.hand(opponent));
            deck_changed += usize::from(again.deck() != state.deck());
        }
        assert!(
            hand_changed >= 30,
            "the opponent's hand changed {hand_changed} times"
        );
        assert!(deck_changed >= 30, "the deck changed {deck_changed} times");
    }
}

#[test]
fn the_bag_is_shuffled_but_keeps_its_tokens() {
    let state = midgame(4, 10);
    let mut order_changed = 0;
    for seed in 0..SEEDS {
        let again = state.with_hidden_reshuffled(One, seed);
        assert_eq!(sorted(again.bag()), sorted(state.bag()));
        order_changed += usize::from(again.bag() != state.bag());
    }
    assert!(
        order_changed >= 30,
        "the bag order changed {order_changed} times"
    );
}

#[test]
fn the_same_seed_gives_the_same_state_and_the_original_is_left_alone() {
    let state = midgame(6, 45);
    let copy = state.clone();
    for viewer in Player::ALL {
        let a = state.with_hidden_reshuffled(viewer, 99);
        let b = state.with_hidden_reshuffled(viewer, 99);
        assert_eq!(a, b);
        assert_ne!(a, state.with_hidden_reshuffled(viewer, 100));
    }
    assert_eq!(state, copy);
}

#[test]
fn the_games_own_random_generator_is_dealt_again_from_the_seed_too() {
    // Two positions that differ only in their generator's seed. If the reshuffle kept the old
    // generator, the states would pull different tokens afterwards. They do not.
    let build = |seed| {
        Position::new()
            .hand(One, &cards(&[1, 2]))
            .hand(Two, &cards(&[3, 4]))
            .seed(seed)
            .build()
            .unwrap()
    };
    assert_ne!(build(1), build(2));
    for viewer in Player::ALL {
        assert_eq!(
            build(1).with_hidden_reshuffled(viewer, 7),
            build(2).with_hidden_reshuffled(viewer, 7)
        );
    }
}

#[test]
fn the_opponents_three_sky_tokens_are_pooled_with_the_bag_and_pulled_again() {
    let mut pulls = std::collections::HashSet::new();
    for game in 0..SEEDS {
        let state = sky_pick(game);
        // Player Two is not to move, so Two does not see the three that Player One pulled.
        assert_eq!(state.to_move(), One);
        for seed in 0..SEEDS {
            let again = state.with_hidden_reshuffled(Two, seed);
            assert_eq!(again.phase(), Phase::SkyPick);
            assert_eq!(again.held().len(), 3);
            assert_eq!(again.bag().len(), state.bag().len());
            assert_eq!(again.observation(Two), state.observation(Two));
            assert_eq!(again.observation(Two).held, HeldTokens::Hidden(3));
            check_all(&again);
            pulls.insert(sorted(
                &again.held().iter().map(|t| t.kind()).collect::<Vec<_>>(),
            ));
        }
        if game == 0 {
            // The three can be picked from and played on as usual.
            let mut again = state.with_hidden_reshuffled(Two, 5);
            let kind = again.held()[0].kind();
            apply_all(&mut again, &[Action::PickToken(kind)]);
            check_all(&again);
        }
    }
    assert!(
        pulls.len() > 5,
        "only {} different sets of three",
        pulls.len()
    );
}

#[test]
fn the_firing_players_own_three_sky_tokens_are_not_touched() {
    let state = sky_pick(3);
    for seed in 0..SEEDS {
        let again = state.with_hidden_reshuffled(One, seed);
        assert_eq!(again.held(), state.held());
        assert_eq!(again.observation(One), state.observation(One));
        check_all(&again);
    }
}

#[test]
fn a_coin_in_the_middle_of_a_sky_pick_does_not_unhide_the_three() {
    let mut state = sky_pick(8);
    apply_all(&mut state, &[Action::SpendCoin]);
    assert_eq!(state.phase(), Phase::Bottom);
    let mut changed = 0;
    for seed in 0..SEEDS {
        let again = state.with_hidden_reshuffled(Two, seed);
        assert_eq!(again.observation(Two), state.observation(Two));
        assert_eq!(again.held().len(), 3);
        check_all(&again);
        changed += usize::from(again.held() != state.held());
    }
    assert!(
        changed >= 30,
        "the three were pulled again only {changed} times"
    );
}

#[test]
fn bottomed_histories_stay_as_they_are() {
    let mut state = Position::new()
        .phase(Phase::Score)
        .hand(One, &cards(&[1, 2]))
        .hand(Two, &cards(&[3, 4]))
        .build()
        .unwrap();
    let bottom = |n| Action::BottomCard(card(n));
    apply_all(
        &mut state,
        &[Action::SpendCoin, bottom(5), bottom(1), Action::Done],
    );
    apply_all(&mut state, &[Action::SpendCoin, bottom(8), bottom(3)]);
    for viewer in Player::ALL {
        for seed in 0..5 {
            let again = state.with_hidden_reshuffled(viewer, seed);
            assert_eq!(again.bottomed(One), cards(&[5, 1]));
            assert_eq!(again.bottomed(Two), cards(&[8, 3]));
        }
    }
}
