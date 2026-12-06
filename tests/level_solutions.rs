//! Scripted runs through the shipped levels: proof that each one can be finished.

use std::fs;
use std::path::PathBuf;
use together_home::sim::level::parse_level;
use together_home::sim::player::PlayerInput;
use together_home::sim::world::World;

const IDLE: PlayerInput = PlayerInput { left: false, right: false, jump: false };

#[derive(Clone)]
struct Bot {
    w: World,
}

fn dir_input(dir: i8, jump: bool) -> PlayerInput {
    PlayerInput { left: dir < 0, right: dir > 0, jump }
}

impl Bot {
    fn load(file: &str) -> Bot {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("levels").join(file);
        let text = fs::read_to_string(path).unwrap();
        Bot { w: World::new(parse_level(&text).unwrap()) }
    }

    fn step(&mut self, i: usize, input: PlayerInput) {
        let mut inputs = [IDLE, IDLE];
        inputs[i] = input;
        self.w.step(inputs);
    }

    fn step_both(&mut self, a: PlayerInput, b: PlayerInput) {
        self.w.step([a, b]);
    }

    fn cx(&self, i: usize) -> f32 {
        self.w.players[i].body.center_x()
    }

    fn settle(&mut self) {
        for _ in 0..240 {
            if self.w.players.iter().all(|p| p.on_ground || !p.alive()) {
                return;
            }
            self.w.step([IDLE, IDLE]);
        }
        panic!("never settled: {:?}", self.where_());
    }

    fn where_(&self) -> String {
        let p = |i: usize| {
            let b = self.w.players[i].body;
            format!("P{} x={:.1} bottom={:.1} deaths={}", i + 1, b.x, b.bottom(), self.w.deaths[i])
        };
        format!("{} | {} | frame {}", p(0), p(1), self.w.frame)
    }

    /// Walks player `i` until its centre is at `x`, or it is blocked.
    fn walk_to(&mut self, i: usize, x: f32) {
        let mut stuck = 0;
        for _ in 0..1200 {
            let d = x - self.cx(i);
            if d.abs() <= 0.75 {
                break;
            }
            let before = self.w.players[i].body.x;
            self.step(i, dir_input(if d > 0.0 { 1 } else { -1 }, false));
            stuck = if (self.w.players[i].body.x - before).abs() < 0.01 { stuck + 1 } else { 0 };
            if stuck > 5 {
                break;
            }
        }
        self.settle();
    }

    /// Holds jump (and a direction) for `frames`, then lets go and waits to land.
    fn hop(&mut self, i: usize, dir: i8, frames: u32) {
        for _ in 0..frames {
            self.step(i, dir_input(dir, true));
        }
        self.step(i, IDLE);
        self.settle();
    }

    /// Idles until `cond` holds; false if it never does within `max` frames.
    fn wait_until(&mut self, max: u32, cond: impl Fn(&Bot) -> bool) -> bool {
        for _ in 0..max {
            if cond(self) {
                return true;
            }
            self.w.step([IDLE, IDLE]);
        }
        false
    }

    /// Runs each attempt on a copy of the world and keeps the first one after which `ok` holds.
    fn first_working<A: Fn(&mut Bot) -> bool>(
        &mut self,
        attempts: impl IntoIterator<Item = A>,
        ok: impl Fn(&Bot) -> bool,
    ) {
        for attempt in attempts {
            let mut trial = self.clone();
            if attempt(&mut trial) && ok(&trial) {
                *self = trial;
                return;
            }
        }
        panic!("no attempt worked: {}", self.where_());
    }

    fn assert_no_deaths(&self) {
        assert_eq!(self.w.deaths, [0, 0], "died: {}", self.where_());
    }

    fn assert_stands_on(&self, i: usize, top: f32) {
        assert_eq!(self.w.players[i].body.bottom(), top, "{}", self.where_());
    }
}

#[test]
fn level_1_can_be_finished() {
    let mut b = Bot::load("01-first-steps.txt");
    b.settle();
    // P2 goes first along the ground: step, 2-high block, spike pit, then waits by the door.
    for i in [1, 0] {
        b.walk_to(i, 200.0); // blocked by the 1-high step
        b.hop(i, 1, 20);
        b.walk_to(i, 200.0); // blocked by the 2-high block
        b.hop(i, 1, 20);
        b.assert_stands_on(i, 240.0);
        b.walk_to(i, 180.0); // right edge of the block
        b.hop(i, 1, 45); // over the spike pit
        b.assert_no_deaths();
        b.assert_stands_on(i, 272.0);
        if i == 1 {
            b.walk_to(1, 424.0); // left half of the door
        }
    }
    // P1 climbs E -> F -> G -> H for the key.
    b.walk_to(0, 276.0);
    b.hop(0, 1, 25);
    b.assert_stands_on(0, 240.0);
    b.walk_to(0, 340.0);
    b.hop(0, 1, 25);
    b.assert_stands_on(0, 208.0);
    b.walk_to(0, 404.0);
    b.hop(0, 1, 25);
    b.assert_stands_on(0, 176.0);
    b.walk_to(0, 418.0);
    b.hop(0, -1, 30);
    b.assert_stands_on(0, 144.0);
    b.walk_to(0, 360.0);
    assert_eq!(b.w.key.holder, Some(0), "{}", b.where_());
    // Down past G to the floor, then into the right half of the door.
    b.walk_to(0, 490.0);
    b.assert_stands_on(0, 272.0);
    b.walk_to(0, 440.0);
    b.assert_no_deaths();
    assert!(b.w.door_open, "{}", b.where_());
    b.step_both(IDLE, IDLE);
    assert!(b.w.complete, "{}", b.where_());
}

#[test]
fn level_2_can_be_finished() {
    let mut b = Bot::load("02-too-high.txt");
    b.settle();
    // P1 becomes the ladder next to the spike pocket; P2 climbs on and jumps to the key shelf.
    b.walk_to(0, 88.0);
    b.walk_to(1, 60.0); // blocked by P1
    b.hop(1, -1, 8);
    b.assert_stands_on(1, 258.0);
    b.hop(1, -1, 25);
    b.assert_stands_on(1, 224.0);
    b.walk_to(1, 40.0);
    assert_eq!(b.w.key.holder, Some(1), "{}", b.where_());
    // Back down (over P1's head) and off to the right.
    b.walk_to(1, 330.0);
    b.walk_to(0, 300.0);
    for i in [1, 0] {
        b.walk_to(i, 330.0); // blocked by the 2-high wall
        b.hop(i, 1, 20);
        b.walk_to(i, 326.0); // a step back from the spikes
        b.hop(i, 1, 40);
        b.assert_no_deaths();
        b.assert_stands_on(i, 256.0);
        b.walk_to(i, if i == 1 { 456.0 } else { 440.0 });
    }
    assert!(b.w.door_open, "{}", b.where_());
    b.step_both(IDLE, IDLE);
    assert!(b.w.complete, "{}", b.where_());
}

/// P1 carries P2 under the high fruit (col 11); P1 jumps, P2 jumps `delay` frames later.
fn launch_for_fruit(delay: Option<u32>, carrier_jumps: bool) -> bool {
    let mut b = Bot::load("02-too-high.txt");
    b.settle();
    let fruit = b.w.fruits.iter().position(|f| f.body.y < 190.0).expect("high fruit");
    let fx = b.w.fruits[fruit].body.center_x();
    b.walk_to(0, fx);
    b.walk_to(1, fx + 20.0);
    b.hop(1, -1, 10);
    b.walk_to(1, fx);
    assert!((b.w.players[1].body.bottom() - b.w.players[0].body.y).abs() < 0.05, "not stacked: {}", b.where_());
    for k in 0..60 {
        let carrier = PlayerInput { jump: carrier_jumps, ..IDLE };
        let rider = PlayerInput { jump: delay.is_some_and(|d| k >= d), ..IDLE };
        b.step_both(carrier, rider);
    }
    b.w.fruits[fruit].taken_by.is_some()
}

#[test]
fn level_2_high_fruit_needs_a_launch() {
    assert!(!launch_for_fruit(Some(0), false), "a plain stack jump should not reach it");
    assert!(!launch_for_fruit(None, true), "a launch without the rider jumping should not reach it");
    assert!((0..8).any(|d| launch_for_fruit(Some(d), true)), "carrier jump + rider jump should reach it");
}

fn no_deaths(b: &Bot) -> bool {
    b.w.deaths == [0, 0]
}

#[test]
fn level_3_can_be_finished() {
    let mut b = Bot::load("03-mushroom-hall.txt");
    b.settle();
    let zone_a_clear = |b: &Bot| b.w.mushrooms.iter().all(|m| m.body.x > 240.0 || !m.alive());
    // P2 climbs block A and drops onto the patrolling mushroom.
    b.walk_to(1, 200.0);
    b.hop(1, 1, 8);
    b.assert_stands_on(1, 256.0);
    let attempts = (16..24).step_by(2).flat_map(|frames| (0..40).map(move |lead| (frames, lead)));
    b.first_working(
        attempts.map(|(frames, lead)| {
            move |b: &mut Bot| {
                let near = |b: &Bot| {
                    b.w.mushrooms.iter().any(|m| m.alive() && m.dir < 0.0 && m.body.x <= 96.0 + lead as f32)
                };
                if !b.wait_until(600, near) {
                    return false;
                }
                b.hop(1, 1, frames);
                true
            }
        }),
        |b| no_deaths(b) && zone_a_clear(b),
    );
    // Both cross block B and the spikes; P2 becomes the ladder next to the key platform.
    b.walk_to(1, 344.0);
    b.walk_to(0, 200.0);
    b.hop(0, 1, 8);
    for i in [1, 0] {
        b.walk_to(i, 230.0); // blocked by block B
        b.hop(i, 1, 20);
        b.assert_stands_on(i, 240.0);
        b.walk_to(i, 236.0);
        b.hop(i, 1, 45);
        b.assert_no_deaths();
        b.walk_to(i, 344.0);
    }
    b.assert_stands_on(1, 272.0);
    b.hop(0, 1, 8);
    b.assert_stands_on(0, 258.0);
    // P1 times the jump onto the platform while the mushrooms are away on the right.
    b.first_working(
        (370..392).step_by(2).flat_map(|clear| (0..12).step_by(2).map(move |delay| (clear, delay))).map(|(clear, delay)| {
            move |b: &mut Bot| {
                // The left end of the platform, where P1 lands, is free of mushrooms.
                if !b.wait_until(900, |b| b.w.mushrooms.iter().all(|m| m.body.x > clear as f32)) {
                    return false;
                }
                b.wait_until(delay, |_| false);
                b.hop(0, 1, 25);
                b.w.players[0].body.bottom() == 224.0
            }
        }),
        // Landed alive, with room to react to the next mushroom.
        |b| {
            let me = b.w.players[0].body;
            no_deaths(b) && b.w.mushrooms.iter().all(|m| m.dir > 0.0 || m.body.x - me.right() >= 8.0)
        },
    );
    // Stomp each mushroom as it walks over, then take the key.
    let alive = |b: &Bot| b.w.mushrooms.iter().filter(|m| m.alive()).count();
    while alive(&b) > 0 {
        let before = alive(&b);
        b.first_working(
            (0..30).map(|lead| {
                move |b: &mut Bot| {
                    let me = b.w.players[0].body;
                    let near = |b: &Bot| {
                        b.w.mushrooms.iter().any(|m| m.alive() && m.dir < 0.0 && m.body.x - me.right() <= lead as f32)
                    };
                    if !b.wait_until(900, near) {
                        return false;
                    }
                    b.hop(0, 0, 12);
                    true
                }
            }),
            move |b| no_deaths(b) && alive(b) < before,
        );
    }
    b.wait_until(30, |_| false);
    assert!(b.w.mushrooms.is_empty(), "{}", b.where_());
    b.walk_to(0, 408.0);
    assert_eq!(b.w.key.holder, Some(0), "{}", b.where_());
    // Back over P2's head into the door.
    b.walk_to(0, 300.0);
    b.walk_to(1, 312.0);
    b.assert_no_deaths();
    assert!(b.w.door_open, "{}", b.where_());
    b.step_both(IDLE, IDLE);
    assert!(b.w.complete, "{}", b.where_());
}

/// Puts player `i` standing with its feet at `bottom` and centre at `cx`.
fn place(b: &mut Bot, i: usize, cx: f32, bottom: f32) {
    let p = &mut b.w.players[i];
    p.body.x = cx - p.body.w / 2.0;
    p.body.y = bottom - p.body.h;
    p.vx = 0.0;
    p.vy = 0.0;
}

/// Player 1 alone (player 2 parked far away) tries every jump from every
/// spot in `spots` (centre x, feet y); none may reach the key.
fn solo_never_gets_key(file: &str, park_x: f32, spots: &[(f32, f32)], dir: i8) {
    let mut base = Bot::load(file);
    place(&mut base, 1, park_x, 272.0);
    for &(cx, bottom) in spots {
        for frames in (1..=45).step_by(2) {
            let mut b = base.clone();
            place(&mut b, 0, cx, bottom);
            b.settle();
            for _ in 0..frames {
                b.step(0, dir_input(dir, true));
            }
            for _ in 0..90 {
                b.step(0, dir_input(dir, false));
            }
            assert_ne!(b.w.key.holder, Some(0), "solo reached the key from x={cx} with {frames} frames");
        }
    }
}

#[test]
fn level_2_key_needs_two_players() {
    // Floor in front of the spike pocket, and the floor under the fruit shelf.
    let spots: Vec<_> = (0..40).map(|k| (86.0 + k as f32 * 3.0, 272.0)).collect();
    solo_never_gets_key("02-too-high.txt", 270.0, &spots, -1);
}

#[test]
fn level_3_key_needs_two_players() {
    // Floor between the spikes and the platform, and the top of block B.
    let mut spots: Vec<_> = (0..24).map(|k| (278.0 + k as f32 * 3.0, 272.0)).collect();
    spots.extend([(226.0, 240.0), (232.0, 240.0), (238.0, 240.0)]);
    solo_never_gets_key("03-mushroom-hall.txt", 40.0, &spots, 1);
}
