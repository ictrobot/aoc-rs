use utils::array::ArrayVec;
use utils::prelude::*;

/// Simulating a recursive card game.
///
/// The key optimization is that player 1 always wins a subgame if they hold its highest card, as
/// nothing beats it, so they can never run out of cards.
///
/// Additionally, player 1 can still win when player 2 has higher cards. After each round the
/// winner's card is added to the end of their deck followed by the other card, so after the
/// starting cards every other card drawn is a card that won its previous round. If one deck has an
/// odd length and the other has an even length, cards that won their previous round are never drawn
/// against each other. If there are also not enough cards for player 2's higher cards to start
/// another subgame, they win every round they are drawn in, and player 1's highest card can only
/// lose to them. Therefore, player 1 always wins a subgame if they still hold their highest card
/// once it and each of player 2's higher cards have been drawn, as it will then never be drawn
/// against any of them.
///
/// In puzzle inputs where player 1 starts with the 50, the first optimization is most useful, but
/// when player 2 starts with the 50, the second is most useful.
#[derive(Clone, Debug)]
pub struct Day22 {
    player1: Vec<u8>,
    player2: Vec<u8>,
}

const MAX_CARDS: usize = 64;

impl Day22 {
    pub fn new(input: &str, _: InputType) -> Result<Self, InputError> {
        let deck = parser::number_range(1..=MAX_CARDS as u8)
            .with_consumed()
            .repeat(parser::eol(), 1);
        let (player1, player2) = deck
            .with_prefix("Player 1:".with_eol())
            .with_eol()
            .with_eol()
            .then(deck.with_prefix("Player 2:".with_eol()))
            .parse_complete(input)?;

        let mut seen = 0u64;
        for &(card, position) in player1.iter().chain(&player2) {
            let bit = 1 << (card - 1);
            if seen & bit != 0 {
                return Err(InputError::new(input, position, "duplicate card"));
            }
            seen |= bit;
        }

        Ok(Self {
            player1: player1.into_iter().map(|(card, _)| card).collect(),
            player2: player2.into_iter().map(|(card, _)| card).collect(),
        })
    }

    #[must_use]
    pub fn part1(&self) -> u64 {
        Self::play(&self.player1, &self.player2, false, false).1
    }

    #[must_use]
    pub fn part2(&self) -> u64 {
        Self::play(&self.player1, &self.player2, true, false).1
    }

    fn play(player1: &[u8], player2: &[u8], recursive: bool, subgame: bool) -> (bool, u64) {
        let mut buffer1 = [0u8; 2 * MAX_CARDS];
        let mut buffer2 = [0u8; 2 * MAX_CARDS];
        let (mut start, mut end1, mut end2) = (0, player1.len(), player2.len());
        buffer1[..end1].copy_from_slice(player1);
        buffer2[..end2].copy_from_slice(player2);

        let mut tortoise = [ArrayVec::<u8, MAX_CARDS>::new(), ArrayVec::new()];
        let mut round = 1u32;
        loop {
            let (player1, player2) = (&buffer1[start..end1], &buffer2[start..end2]);
            if player1.is_empty() || player2.is_empty() {
                let score = if subgame {
                    0
                } else {
                    let winner = if player2.is_empty() { player1 } else { player2 };
                    winner
                        .iter()
                        .rev()
                        .enumerate()
                        .map(|(i, &card)| (i + 1) as u64 * u64::from(card))
                        .sum()
                };
                return (player2.is_empty(), score);
            }

            // Brent's algorithm for cycle detection
            if [player1, player2] == tortoise {
                // Calculating the score here would be incorrect as Brent's algorithm doesn't find
                // the first repeat
                assert!(subgame, "no solution found: main game repeats");
                return (true, 0);
            }
            if round >= 16 && round.is_power_of_two() {
                // Check again as player 1's highest card may now be drawn against different cards
                if subgame && Self::player1_always_wins(player1, player2) {
                    return (true, 0);
                }

                tortoise = [
                    ArrayVec::from_slice(player1).unwrap(),
                    ArrayVec::from_slice(player2).unwrap(),
                ];
            }

            let (card1, card2) = (player1[0], player2[0]);
            let (count1, count2) = (usize::from(card1), usize::from(card2));
            let player1_wins = if recursive && player1.len() > count1 && player2.len() > count2 {
                let (sub1, sub2) = (&player1[1..=count1], &player2[1..=count2]);
                let holds_highest_card = sub1.iter().max() > sub2.iter().max();

                holds_highest_card
                    || Self::player1_always_wins(sub1, sub2)
                    || Self::play(sub1, sub2, true, true).0
            } else {
                card1 > card2
            };

            // Write both possible winners then advance only the winner's end
            buffer1[end1..end1 + 2].copy_from_slice(&[card1, card2]);
            buffer2[end2..end2 + 2].copy_from_slice(&[card2, card1]);
            end1 += 2 * usize::from(player1_wins);
            end2 += 2 * usize::from(!player1_wins);

            start += 1;
            if start == MAX_CARDS {
                buffer1.copy_within(MAX_CARDS.., 0);
                buffer2.copy_within(MAX_CARDS.., 0);
                (start, end1, end2) = (0, end1 - MAX_CARDS, end2 - MAX_CARDS);
            }

            round += 1;
        }
    }

    fn player1_always_wins(player1: &[u8], player2: &[u8]) -> bool {
        let cards = player1.len() + player2.len();
        if cards.is_multiple_of(2) {
            return false;
        }

        let (first_draw, &player1_highest) = player1
            .iter()
            .enumerate()
            .max_by_key(|&(_, card)| card)
            .unwrap();

        if cards > usize::from(player1_highest) + 1 {
            // There are enough cards for player 2's higher cards to start another subgame
            return false;
        }

        let first_draw_higher = match player2.get(first_draw) {
            Some(&card) => card > player1_highest,
            // After the starting cards player 2 draws pairs of their winning card followed by the
            // card they won from player 1. Only their winning cards could be higher than player 1's
            // highest card
            None => (first_draw - player2.len()).is_multiple_of(2),
        };
        if first_draw_higher {
            return false;
        }

        // After player 1's starting cards their highest card could be drawn against every other
        // card remaining in player 2's starting cards
        player2
            .iter()
            .skip(player1.len())
            .step_by(2)
            .all(|&card| card < player1_highest)
    }
}

examples!(Day22 -> (u64, u64) [
    {file: "day22_example0.txt", part1: 306, part2: 291},
]);
