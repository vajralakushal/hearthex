//! The decision points of a turn (`RULES.md` §9).

use crate::action::ActionKind;

/// What the player to move is choosing right now.
///
/// Each phase offers a fixed set of [`ActionKind`]s, listed on the variant and returned
/// by [`Phase::action_kinds`]. Which exact actions are legal depends on the position.
/// `SpendCoin` is also offered in every phase before REFRESH when the player has a
/// coin, has not spent one this turn, and the deck is not empty (R-11, R-28).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Phase {
    /// Start of the turn. `Pull`.
    TurnStart,
    /// Holding a pulled token (the turn's pull, a Yellow's pull, or a Sky's pick).
    /// `Space`: where to place it.
    Place,
    /// Just placed a token that may fire. `Fire` or `Done`.
    AfterPlace,
    /// A Sky pulled 3 tokens. `PickToken`: which kind to place.
    SkyPick,
    /// Red fired. `Space`: the adjacent token to move.
    RedSource,
    /// `Space`: where the Red moves it.
    RedDestination,
    /// Navy fired. `Space`: the first adjacent token to move.
    NavyFirstSource,
    /// `Space`: where the first token goes.
    NavyFirstDestination,
    /// `Space`: a second adjacent token to move, or `Done` to stop.
    NavySecondSource,
    /// `Space`: where the second token goes.
    NavySecondDestination,
    /// Purple fired. `Space`: the first token to swap.
    PurpleFirst,
    /// `Space`: the second token to swap.
    PurpleSecond,
    /// Green fired. `Space`: the adjacent unfired token to fire.
    GreenTarget,
    /// The Green's target is a hybrid. `Fire`: which of its two abilities to use.
    GreenAbility,
    /// A coin was spent and the hand holds more than 2 cards. `BottomCard`.
    Bottom,
    /// SCORE. `ScoreCard` or `Done`.
    Score,
    /// The opponent's last chance after the final turn. `ScoreCard` or `Done`.
    LastChance,
    /// The game is over. No actions.
    GameOver,
}

impl Phase {
    pub const ALL: [Phase; 18] = [
        Phase::TurnStart,
        Phase::Place,
        Phase::AfterPlace,
        Phase::SkyPick,
        Phase::RedSource,
        Phase::RedDestination,
        Phase::NavyFirstSource,
        Phase::NavyFirstDestination,
        Phase::NavySecondSource,
        Phase::NavySecondDestination,
        Phase::PurpleFirst,
        Phase::PurpleSecond,
        Phase::GreenTarget,
        Phase::GreenAbility,
        Phase::Bottom,
        Phase::Score,
        Phase::LastChance,
        Phase::GameOver,
    ];

    /// The kinds of action this phase can offer, `SpendCoin` included.
    pub const fn action_kinds(self) -> &'static [ActionKind] {
        use ActionKind::{BottomCard, Done, Fire, PickToken, Pull, ScoreCard, Space, SpendCoin};
        match self {
            Phase::TurnStart => &[Pull, SpendCoin],
            Phase::AfterPlace => &[Fire, Done, SpendCoin],
            Phase::SkyPick => &[PickToken, SpendCoin],
            Phase::Place
            | Phase::RedSource
            | Phase::RedDestination
            | Phase::NavyFirstSource
            | Phase::NavyFirstDestination
            | Phase::NavySecondDestination
            | Phase::PurpleFirst
            | Phase::PurpleSecond
            | Phase::GreenTarget => &[Space, SpendCoin],
            Phase::NavySecondSource => &[Space, Done, SpendCoin],
            Phase::GreenAbility => &[Fire, SpendCoin],
            Phase::Bottom => &[BottomCard],
            Phase::Score | Phase::LastChance => &[ScoreCard, Done, SpendCoin],
            Phase::GameOver => &[],
        }
    }
}
