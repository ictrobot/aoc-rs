use utils::array::ArrayVec;
use utils::prelude::*;

/// Simulating moves in a circular list.
///
/// The key optimization is storing the circle as a queue. The three cups picked up by each move
/// are stored separately and only inserted at the front after the destination is popped.
#[derive(Clone, Debug)]
pub struct Day23 {
    cups: [u32; 9],
}

#[derive(Clone, Debug)]
struct Circle {
    queue: Vec<u32>,
    front: usize,
    back: usize,
    pending: Vec<u64>,
}

const PART1_CUPS: u32 = 9;
const PART2_CUPS: u32 = 1_000_000;
const CUP_BITS: u32 = PART2_CUPS.bit_width();
const CUP_MASK: u64 = (1 << CUP_BITS) - 1;

impl Day23 {
    pub fn new(input: &str, _: InputType) -> Result<Self, InputError> {
        let cups = parser::byte_range(b'1'..=b'9')
            .map(|b| u32::from(b - b'0'))
            .repeat_n(parser::noop())
            .parse_complete(input)?;

        let mut seen = 0u16;
        for (i, &cup) in cups.iter().enumerate() {
            if seen & (1 << cup) != 0 {
                return Err(InputError::new(input, i, "duplicate cup"));
            }
            seen |= 1 << cup;
        }

        Ok(Self { cups })
    }

    #[must_use]
    pub fn part1(&self) -> u32 {
        // Using a power of two length is ~25% faster, as % len becomes a bitmask
        let mut cups = vec![0; PART1_CUPS.next_power_of_two() as usize];
        cups[0..9].copy_from_slice(&self.cups);

        Self::play::<8>(cups, PART1_CUPS, 100)
            .into_iter()
            .fold(0, |answer, cup| answer * 10 + cup)
    }

    #[must_use]
    pub fn part2(&self) -> u64 {
        let mut cups = vec![0; PART2_CUPS.next_power_of_two() as usize];
        cups[0..9].copy_from_slice(&self.cups);
        for i in 9..PART2_CUPS {
            cups[i as usize] = i + 1;
        }

        let [a, b] = Self::play(cups, PART2_CUPS, 10_000_000);
        u64::from(a) * u64::from(b)
    }

    fn play<const N: usize>(queue: Vec<u32>, cups: u32, moves: u32) -> [u32; N] {
        let mut circle = Circle {
            queue,
            front: 0,
            back: cups as usize,
            pending: vec![0; cups as usize + 1],
        };

        for _ in 0..moves {
            let [current, a, b, c] = circle.pop_front_4();

            let mut dest = current;
            loop {
                dest = if dest == 1 { cups } else { dest - 1 };
                if dest != a && dest != b && dest != c {
                    break;
                }
            }

            // Every move pops the cup one higher than its destination. dest + 1 is now after dest,
            // so dest is popped, clearing its pending cups, before it is a destination again
            circle.set_pending(dest, [a, b, c]);
            circle.push_back(current);
        }

        circle.after_1()
    }
}

impl Circle {
    fn push_back(&mut self, cup: u32) {
        let len = self.queue.len();
        self.queue[self.back % len] = cup;
        self.back += 1;
    }

    fn set_pending(&mut self, cup: u32, [a, b, c]: [u32; 3]) {
        let packed = u64::from(a) | (u64::from(b) << CUP_BITS) | (u64::from(c) << (CUP_BITS * 2));
        self.pending[cup as usize] = packed;
    }

    fn get_pending(&self, cup: u32) -> Option<[u32; 3]> {
        let packed = self.pending[cup as usize];
        if packed == 0 {
            return None;
        }
        let a = (packed & CUP_MASK) as u32;
        let b = ((packed >> CUP_BITS) & CUP_MASK) as u32;
        let c = (packed >> (CUP_BITS * 2)) as u32;
        Some([a, b, c])
    }

    #[inline(always)]
    #[expect(clippy::inline_always)]
    fn pop_front_4(&mut self) -> [u32; 4] {
        let len = self.queue.len();

        let mut cups = [0; 7];
        for cup in &mut cups[0..4] {
            *cup = self.queue[self.front % len];
            self.front += 1;
        }

        for i in 0..4 {
            if let Some(pending) = self.get_pending(cups[i]) {
                self.pending[cups[i] as usize] = 0;

                // Insert pending cups after their cup, shifting the later cups
                cups.copy_within(i + 1..4, i + 4);
                cups[i + 1..i + 4].copy_from_slice(&pending);

                // Move the extra cups back to the front of the queue
                for &cup in cups[4..].iter().rev() {
                    self.front -= 1;
                    self.queue[self.front % len] = cup;
                }
            }
        }

        [cups[0], cups[1], cups[2], cups[3]]
    }

    fn after_1<const N: usize>(&self) -> [u32; N] {
        let len = self.queue.len();

        // Start at cup 1 if it is in the queue
        let start_pos = (self.front..self.back)
            .position(|index| self.queue[index % len] == 1)
            .unwrap_or(0);

        let mut stack = Vec::new();
        let mut found_1 = false;
        let mut result = ArrayVec::new();
        for index in (self.front..self.back).cycle().skip(start_pos) {
            stack.push(self.queue[index % len]);

            while let Some(cup) = stack.pop() {
                if found_1 && result.push(cup).is_err() {
                    return result.into_array();
                }
                found_1 |= cup == 1;
                if let Some([a, b, c]) = self.get_pending(cup) {
                    stack.extend([c, b, a]);
                }
            }
        }

        unreachable!()
    }
}

examples!(Day23 -> (u32, u64) [
    {input: "389125467", part1: 67384529, part2: 149245887792},
]);
