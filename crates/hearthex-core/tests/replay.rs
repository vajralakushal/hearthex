//! Law L16: a seed plus the list of actions reproduces the exact same game.

#[path = "common/lcg.rs"]
mod lcg;
#[path = "common/play.rs"]
mod play;

use hearthex_core::{Action, GameState, Outcome, Player};
use lcg::Lcg;

/// Replay `actions` on a fresh game from `seed`, returning the state after each one.
fn replay(seed: u64, actions: &[Action]) -> Vec<GameState> {
    let mut state = GameState::new(seed);
    actions
        .iter()
        .map(|&action| {
            state
                .apply(action)
                .unwrap_or_else(|_| panic!("seed {seed}: replayed {action:?} was rejected"));
            state.clone()
        })
        .collect()
}

fn first_legal(_: &GameState, legal: &[Action]) -> Action {
    legal[0]
}

#[test]
fn replaying_the_seed_and_actions_gives_the_same_state_after_every_step() {
    for seed in 0..100 {
        let mut rng = Lcg(seed + 1);
        let mut recorded = Vec::new();
        let (last, actions) = play::play(seed, play::uniform(&mut rng), |_, _, after| {
            recorded.push(after.clone());
        });
        let replayed = replay(seed, &actions);
        assert_eq!(replayed.len(), recorded.len(), "seed {seed}");
        for (step, (a, b)) in recorded.iter().zip(&replayed).enumerate() {
            assert_eq!(a, b, "seed {seed}: states differ after step {step}");
        }
        assert_eq!(replayed.last(), Some(&last), "seed {seed}");
    }
}

#[test]
fn the_same_actions_on_another_seed_play_a_different_game() {
    // Seed 2 deals other cards and other tokens, so the final states differ.
    let (_, actions) = play::play(1, first_legal, |_, _, _| {});
    let (other, _) = play::play(2, first_legal, |_, _, _| {});
    assert_ne!(replay(1, &actions).last(), Some(&other));
}

// THE PINNED GAMES. If either test fails, the same seed and the same actions now play out
// differently, so every saved replay and every bot trained on the old games breaks. Do not
// change the expected values to make a test pass. Ask Kushal first.

/// Seed 1, always taking the first legal action. In the score phase `Done` is numbered below
/// every `ScoreCard`, so this game never scores: 30 turns of pull, place, done, done (120
/// actions) and the opponent's last chance (1), and both players keep their 3 coins.
#[test]
fn seed_1_with_the_first_legal_action_plays_this_exact_game() {
    let (last, actions) = play::play(1, first_legal, |_, _, _| {});
    assert_eq!(actions.len(), 121);
    assert_eq!(last.scores(), [3, 3]);
    assert_eq!(last.outcome(), Some(Outcome::SharedWin));
}

/// Seed 1 again, with the uniform random policy driven by `Lcg(25)`. This game fires 11 times
/// (Yellow 1, Sky 5, Red 0, Navy 1, Purple 2, Green 2), spends all 6 coins, lasts 23 turns because
/// the Yellows' and Skys' pulls take tokens out of the bag, and ends 0 to 2 for Player Two, who
/// scores one card (worth 2) and has no coin left. The test generator is part of the pin: changing
/// `tests/common/lcg.rs` moves it.
///
/// The coin added `SpendCoin` and `BottomCard` actions, so the same stream picks other actions than
/// before: the game used to take 124 actions and end 3 to 7 for Player Two, and now takes 140 and
/// ends 0 to 2 for Player Two. That move was expected, and the first-legal-action game above did not
/// move: `Pull` and `Done` are numbered below `SpendCoin`. (Before the Sky ability, the game took
/// 140 actions and ended in a shared win 3 to 3. Before the Yellow ability, it took 159 actions and
/// ended 3 to 7 for Player Two. Before the Navy, Purple and Green abilities, it took 129 actions and
/// ended 3 to 7 for Player Two. Before the Red ability, it took 125 actions and ended 10 to 5 for
/// Player One.)
#[test]
fn seed_1_with_the_random_policy_plays_this_exact_game() {
    let mut rng = Lcg(25);
    let (last, actions) = play::play(1, play::uniform(&mut rng), |_, _, _| {});
    assert_eq!(actions.len(), 140);
    assert_eq!(last.scores(), [0, 2]);
    assert_eq!(last.outcome(), Some(Outcome::Win(Player::Two)));
}
