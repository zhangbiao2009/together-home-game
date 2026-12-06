//! Scripted runs through the shipped levels: proof that each one can be finished.

use std::fs;
use std::ops::Range;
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
            // A finished level stops moving, even with someone mid-air in the door.
            if self.w.complete || self.w.players.iter().all(|p| p.on_ground || !p.alive()) {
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

    /// Holds jump for `frames`, pressing `dir` only from frame `from` on
    /// (jump straight up first, then steer); then lets go and waits to land.
    fn hop_late(&mut self, i: usize, dir: i8, frames: u32, from: u32) {
        for k in 0..frames {
            self.step(i, dir_input(if k >= from { dir } else { 0 }, true));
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

    /// Rider `r` walks up to `c` (standing still) and hops onto its head, moving `dir`.
    fn climb_on(&mut self, r: usize, c: usize, dir: i8) {
        self.walk_to(r, self.cx(c)); // blocked by the carrier
        self.hop(r, dir, 10);
        assert!(self.stacked(r, c), "not on the head: {}", self.where_());
    }

    fn stacked(&self, r: usize, c: usize) -> bool {
        let (a, b) = (self.w.players[r].body, self.w.players[c].body);
        (a.bottom() - b.y).abs() < 0.05 && a.overlaps_x(&b)
    }

    /// Carrier `c` jumps; rider `r` on its head steers `dir` during the frames
    /// in `steer` and presses jump `delay` frames after the carrier. Then both land.
    fn launch(&mut self, c: usize, r: usize, dir: i8, delay: u32, steer: Range<u32>) {
        for k in 0..90 {
            let mut inputs = [IDLE, IDLE];
            inputs[c] = PlayerInput { jump: true, ..IDLE };
            inputs[r] = dir_input(if steer.contains(&k) { dir } else { 0 }, k >= delay);
            self.w.step(inputs);
        }
        self.settle();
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

/// Plain walking (0), then jumps held for 1, 3, ... 45 frames.
fn jump_lengths() -> impl Iterator<Item = u32> {
    std::iter::once(0).chain((1..=45).step_by(2))
}

/// Player 1 alone (player 2 parked far away at `park`: centre x, feet y)
/// walks and tries every jump from every spot in `spots` (centre x, feet y);
/// none may reach the key.
fn solo_never_gets_key(file: &str, park: (f32, f32), spots: &[(f32, f32)], dir: i8) {
    solo_never_gets_key_in(Bot::load(file), park, spots, dir);
}

/// Same as `solo_never_gets_key`, starting from `base` (a level with something changed).
fn solo_never_gets_key_in(mut base: Bot, park: (f32, f32), spots: &[(f32, f32)], dir: i8) {
    place(&mut base, 1, park.0, park.1);
    for &(cx, bottom) in spots {
        for frames in jump_lengths() {
            let mut b = base.clone();
            place(&mut b, 0, cx, bottom);
            b.settle();
            // Checked every frame: a key carried on into the door is used up and has no holder.
            for k in 0..frames + 90 {
                b.step(0, dir_input(dir, k < frames));
                let got = b.w.key.holder == Some(0) || b.w.key.used;
                assert!(!got, "solo reached the key from x={cx} with {frames} frames");
            }
        }
    }
}

#[test]
fn level_2_key_needs_two_players() {
    // Floor in front of the spike pocket, and the floor under the fruit shelf.
    let spots: Vec<_> = (0..40).map(|k| (86.0 + k as f32 * 3.0, 272.0)).collect();
    solo_never_gets_key("02-too-high.txt", (270.0, 272.0), &spots, -1);
}

#[test]
fn level_3_key_needs_two_players() {
    // Floor between the spikes and the platform, and the top of block B.
    let mut spots: Vec<_> = (0..24).map(|k| (278.0 + k as f32 * 3.0, 272.0)).collect();
    spots.extend([(226.0, 240.0), (232.0, 240.0), (238.0, 240.0)]);
    solo_never_gets_key("03-mushroom-hall.txt", (40.0, 272.0), &spots, 1);
}

#[test]
fn level_4_can_be_finished() {
    let mut b = Bot::load("04-hold-the-gate.txt");
    b.settle();
    assert!(!b.w.gates_open, "{}", b.where_());
    // P2 waits by the gate while P1 holds the left plate.
    b.walk_to(1, 220.0);
    b.walk_to(0, 168.0);
    assert!(b.w.gates_open, "{}", b.where_());
    b.walk_to(1, 290.0);
    b.hop(1, 1, 40); // over the spikes onto the key platform
    b.assert_stands_on(1, 240.0);
    b.walk_to(1, 360.0);
    assert_eq!(b.w.key.holder, Some(1), "{}", b.where_());
    // Up to the high shelf for the fruit, then down onto the right plate.
    b.walk_to(1, 378.0);
    b.hop(1, 1, 25);
    b.assert_stands_on(1, 208.0);
    b.walk_to(1, 424.0);
    assert_eq!(b.w.fruit_count[1], 1, "{}", b.where_());
    b.walk_to(1, 476.0);
    b.walk_to(1, 424.0);
    b.assert_stands_on(1, 272.0);
    // P2 holds the gate open from the far side for P1.
    b.walk_to(0, 290.0);
    assert!(b.w.players[0].body.x > 256.0, "P1 still behind the gate: {}", b.where_());
    b.hop(0, 1, 40);
    b.walk_to(1, 488.0);
    b.walk_to(0, 472.0);
    b.assert_no_deaths();
    assert!(b.w.door_open, "{}", b.where_());
    b.step_both(IDLE, IDLE);
    assert!(b.w.complete, "{}", b.where_());
}

/// Player 1 alone (player 2 parked far away) walks right and tries every
/// jump from every spot; its body never gets past `line_x`.
fn solo_never_passes(file: &str, park: (f32, f32), spots: &[(f32, f32)], line_x: f32) {
    let mut base = Bot::load(file);
    place(&mut base, 1, park.0, park.1);
    for &(cx, bottom) in spots {
        for frames in jump_lengths() {
            let mut b = base.clone();
            place(&mut b, 0, cx, bottom);
            b.settle();
            for k in 0..frames + 90 {
                b.step(0, dir_input(1, k < frames));
                let x = b.w.players[0].body.x;
                assert!(x <= line_x, "solo got to x={x} from x={cx} with {frames} jump frames");
            }
        }
    }
}

#[test]
fn level_4_one_player_cannot_pass_the_gate() {
    // The whole floor in front of the gate (col 15, x 240), the plate included.
    let spots: Vec<_> = (0..40).map(|k| (114.0 + k as f32 * 3.0, 272.0)).collect();
    solo_never_passes("04-hold-the-gate.txt", (40.0, 272.0), &spots, 240.0);
}

/// Waits for the start of the next time the gate opens.
fn wait_for_gate_to_open(b: &mut Bot) {
    assert!(b.wait_until(900, |b| !b.w.gates_open), "gate never closed: {}", b.where_());
    assert!(b.wait_until(900, |b| b.w.gates_open), "gate never opened: {}", b.where_());
}

/// Level 5, right of the gate: P2 is the ladder, P1 takes the key (and the
/// fruit above it) from the shelf, and both come back to the gate.
fn level_5_fetch_key(b: &mut Bot) {
    b.hop(1, 1, 40); // over the spikes
    b.walk_to(1, 370.0); // next to the shelf
    b.walk_to(0, 290.0);
    b.hop(0, 1, 40);
    b.walk_to(0, 370.0); // blocked by P2
    b.hop(0, 1, 8);
    b.assert_stands_on(0, 258.0);
    b.hop(0, 1, 25);
    b.assert_stands_on(0, 224.0);
    b.walk_to(0, 408.0);
    assert_eq!(b.w.key.holder, Some(0), "{}", b.where_());
    b.hop(0, 0, 25);
    let taken = b.w.fruits.iter().filter(|f| f.taken_by.is_some()).count();
    assert_eq!(taken, 2, "the fruit over the spikes and the one over the key: {}", b.where_());
    // Down over P2's head and back over the spikes.
    b.walk_to(0, 345.0);
    b.hop(0, -1, 40);
    b.walk_to(1, 345.0);
    b.hop(1, -1, 40);
    b.assert_no_deaths();
    assert!(b.cx(0) > 272.0 && b.cx(1) > 272.0, "{}", b.where_());
}

#[test]
fn level_5_can_be_finished() {
    let mut b = Bot::load("05-clockwork.txt");
    b.settle();
    // Both wait by the gate and run through while the mushroom is on its plate.
    b.walk_to(1, 248.0);
    b.walk_to(0, 232.0);
    wait_for_gate_to_open(&mut b);
    b.walk_to(1, 290.0);
    b.walk_to(0, 276.0);
    // Inside the gate cell is enough: a gate never closes on a player.
    assert!(b.w.players[0].body.x > 256.0, "P1 still behind the gate: {}", b.where_());
    level_5_fetch_key(&mut b);
    // Back through on the next tick of the clock, into the door.
    wait_for_gate_to_open(&mut b);
    let (first, second) = if b.cx(0) < b.cx(1) { (0, 1) } else { (1, 0) };
    b.walk_to(first, 200.0);
    b.walk_to(second, 230.0);
    assert!(b.w.players[second].body.right() < 256.0, "still behind the gate: {}", b.where_());
    b.walk_to(first, 136.0);
    b.walk_to(second, 152.0);
    b.assert_no_deaths();
    assert!(b.w.door_open, "{}", b.where_());
    b.step_both(IDLE, IDLE);
    assert!(b.w.complete, "{}", b.where_());
}

#[test]
fn level_5_plates_still_work_after_the_mushroom_is_stomped() {
    let mut b = Bot::load("05-clockwork.txt");
    b.settle();
    // P1 hops onto the pen wall and stomps the mushroom as it comes close.
    b.walk_to(0, 140.0);
    b.hop(0, -1, 10);
    b.assert_stands_on(0, 256.0);
    b.first_working(
        (0..90).step_by(2).map(|lead| {
            move |b: &mut Bot| {
                let me = b.w.players[0].body;
                let near = |b: &Bot| {
                    b.w.mushrooms.iter().any(|m| m.alive() && m.dir > 0.0 && me.x - m.body.right() <= lead as f32)
                };
                if !b.wait_until(900, near) {
                    return false;
                }
                // A short jump, still running left as it comes down.
                for k in 0..40 {
                    b.step(0, dir_input(-1, k < 8));
                }
                b.settle();
                true
            }
        }),
        |b| no_deaths(b) && b.w.mushrooms.iter().all(|m| !m.alive()),
    );
    b.wait_until(30, |_| false);
    assert!(b.w.mushrooms.is_empty(), "{}", b.where_());
    // P1 holds the pen plate; P2 goes through and holds the far plate.
    b.walk_to(0, 24.0);
    assert!(b.w.gates_open, "{}", b.where_());
    b.walk_to(1, 290.0);
    b.hop(1, 1, 40);
    b.walk_to(1, 456.0);
    assert!(b.w.gates_open, "{}", b.where_());
    b.walk_to(0, 100.0);
    b.hop(0, 1, 12); // out of the pen
    b.walk_to(0, 290.0);
    assert!(b.w.players[0].body.x > 272.0, "P1 still behind the gate: {}", b.where_());
    // And back: P2 holds the far plate while P1 returns and takes the pen plate.
    b.walk_to(0, 200.0);
    b.walk_to(0, 134.0);
    b.hop(0, -1, 12); // into the pen
    b.walk_to(0, 24.0);
    b.walk_to(1, 345.0);
    b.hop(1, -1, 40);
    b.walk_to(1, 200.0);
    b.assert_no_deaths();
    assert!(b.cx(1) < 256.0, "P2 still behind the gate: {}", b.where_());
}

#[test]
fn level_5_key_needs_two_players() {
    // The floor right of the spikes, all around the key shelf.
    let spots: Vec<_> = (0..45).map(|k| (342.0 + k as f32 * 3.0, 272.0)).collect();
    solo_never_gets_key("05-clockwork.txt", (184.0, 272.0), &spots, 1);
    solo_never_gets_key("05-clockwork.txt", (184.0, 272.0), &spots, -1);
}

#[test]
fn level_6_can_be_finished() {
    let mut b = Bot::load("06-trapdoor.txt");
    b.settle();
    // P2 crosses the spikes and stands on the closed trapdoor.
    b.walk_to(1, 120.0);
    b.hop(1, 1, 40);
    b.walk_to(1, 232.0);
    b.assert_stands_on(1, 160.0);
    // P1 steps on the plate: the trapdoor drops P2 next to the key.
    b.walk_to(0, 88.0);
    assert!(b.w.gates_open, "{}", b.where_());
    b.settle();
    b.assert_stands_on(1, 272.0);
    b.walk_to(1, 264.0);
    assert_eq!(b.w.key.holder, Some(1), "{}", b.where_());
    // Through the open side gate, over the spikes, onto the far plate.
    b.walk_to(1, 320.0);
    b.hop(1, 1, 40);
    b.walk_to(1, 392.0);
    // P1 drops through the trapdoor too and walks out while P2 holds it all open.
    b.walk_to(0, 120.0);
    b.hop(0, 1, 40);
    b.walk_to(0, 232.0);
    b.assert_stands_on(0, 272.0);
    b.walk_to(0, 320.0);
    assert!(b.w.players[0].body.x > 304.0, "P1 still behind the gate: {}", b.where_());
    b.walk_to(1, 472.0);
    b.hop(0, 1, 40);
    b.walk_to(0, 456.0);
    b.assert_no_deaths();
    assert!(b.w.door_open, "{}", b.where_());
    b.step_both(IDLE, IDLE);
    assert!(b.w.complete, "{}", b.where_());
}

#[test]
fn level_6_key_needs_two_players() {
    // The upper floor from the plate to the far side of the trapdoor.
    let spots: Vec<_> = (0..60).map(|k| (82.0 + k as f32 * 3.0, 160.0)).collect();
    solo_never_gets_key("06-trapdoor.txt", (40.0, 160.0), &spots, 1);
}

#[test]
fn level_7_can_be_finished() {
    let mut b = Bot::load("07-window.txt");
    b.settle();
    // P2 is the ladder, standing on the plate: the window opens above.
    b.walk_to(1, 200.0);
    assert!(b.w.gates_open, "{}", b.where_());
    b.walk_to(0, 200.0); // blocked by P2
    b.hop(0, 1, 8);
    b.assert_stands_on(0, 258.0);
    b.hop(0, 1, 25); // through the window
    b.assert_stands_on(0, 224.0);
    // P1 holds the upstairs plate; P2 walks through the bottom gate.
    b.walk_to(0, 280.0);
    b.walk_to(1, 260.0);
    assert!(b.w.players[1].body.x > 240.0, "P2 still behind the gate: {}", b.where_());
    // P1: fruit on the shelf, the key, then down the hole to the door.
    b.walk_to(0, 320.0);
    b.hop(0, 1, 25);
    b.assert_stands_on(0, 192.0);
    b.walk_to(0, 360.0);
    b.walk_to(0, 440.0);
    assert_eq!(b.w.key.holder, Some(0), "{}", b.where_());
    b.walk_to(0, 480.0);
    b.assert_stands_on(0, 272.0);
    b.walk_to(1, 408.0);
    b.walk_to(0, 424.0);
    b.assert_no_deaths();
    assert_eq!(b.w.fruits.iter().filter(|f| f.taken_by.is_some()).count(), 2, "{}", b.where_());
    assert!(b.w.door_open, "{}", b.where_());
    b.step_both(IDLE, IDLE);
    assert!(b.w.complete, "{}", b.where_());
}

#[test]
fn level_7_one_player_cannot_get_through() {
    // The floor in front of the wall (bottom gate at col 14, x 224), the plate included.
    let spots: Vec<_> = (0..32).map(|k| (118.0 + k as f32 * 3.0, 272.0)).collect();
    solo_never_passes("07-window.txt", (40.0, 272.0), &spots, 212.0);
}

#[test]
fn level_8_can_be_finished() {
    let mut b = Bot::load("08-mushroom-bridge.txt");
    b.settle();
    // Wait at the bridge; cross just after the mushroom steps off its plate.
    b.walk_to(1, 116.0);
    b.walk_to(0, 100.0);
    assert!(b.wait_until(900, |b| b.w.gates_open), "{}", b.where_());
    assert!(b.wait_until(900, |b| !b.w.gates_open), "{}", b.where_());
    b.walk_to(1, 216.0);
    b.walk_to(0, 200.0);
    b.assert_no_deaths();
    b.assert_stands_on(0, 240.0);
    // P2 hops onto the pen wall and stomps the mushroom.
    b.hop(1, 1, 10);
    b.assert_stands_on(1, 224.0);
    b.first_working(
        (0..90).step_by(2).map(|lead| {
            move |b: &mut Bot| {
                let me = b.w.players[1].body;
                let near = |b: &Bot| {
                    b.w.mushrooms.iter().any(|m| m.alive() && m.dir < 0.0 && m.body.x - me.right() <= lead as f32)
                };
                if !b.wait_until(900, near) {
                    return false;
                }
                for k in 0..40 {
                    b.step(1, dir_input(1, k < 8));
                }
                b.settle();
                true
            }
        }),
        |b| no_deaths(b) && b.w.mushrooms.iter().all(|m| !m.alive()),
    );
    b.wait_until(30, |_| false);
    assert!(b.w.mushrooms.is_empty(), "{}", b.where_());
    // P1 holds the pen plate while P2 goes through the gate to the far plate.
    b.walk_to(1, 312.0);
    b.walk_to(0, 220.0);
    b.hop(0, 1, 20);
    b.walk_to(0, 248.0);
    assert!(b.w.gates_open, "{}", b.where_());
    b.hop(1, 1, 20);
    b.walk_to(1, 408.0);
    assert!(b.w.gates_open, "{}", b.where_());
    // P1 follows, climbs onto P2 (the far plate keeps the gate open) and up to the key.
    b.walk_to(0, 312.0);
    b.hop(0, 1, 20);
    b.walk_to(0, 408.0); // blocked by P2
    b.hop(0, 1, 8);
    b.assert_stands_on(0, 226.0);
    b.hop(0, 1, 25);
    b.assert_stands_on(0, 192.0);
    b.walk_to(0, 440.0);
    assert_eq!(b.w.key.holder, Some(0), "{}", b.where_());
    b.hop(0, 0, 25);
    b.walk_to(0, 488.0);
    b.walk_to(1, 472.0);
    b.assert_no_deaths();
    assert!(b.w.door_open, "{}", b.where_());
    b.step_both(IDLE, IDLE);
    assert!(b.w.complete, "{}", b.where_());
}

#[test]
fn level_8_key_needs_two_players() {
    // The floor between the gate and the door, plate included.
    let spots: Vec<_> = (0..20).map(|k| (406.0 + k as f32 * 3.0, 240.0)).collect();
    solo_never_gets_key("08-mushroom-bridge.txt", (40.0, 240.0), &spots, 1);
    solo_never_gets_key("08-mushroom-bridge.txt", (40.0, 240.0), &spots, -1);
}

/// Level 9: player `i`, standing on a pen wall, stomps the mushroom in the
/// pen as it walks toward the wall (`dir` is the direction of the jump).
fn level_9_stomp(b: &mut Bot, i: usize, dir: i8, upper: bool) {
    let in_pen = move |m: &together_home::sim::mushroom::Mushroom| m.alive() && (m.body.y < 240.0) == upper;
    let attempts = [8, 4, 0].into_iter().flat_map(|jf| (0..90).step_by(2).map(move |lead| (jf, lead)));
    b.first_working(
        attempts.map(|(jf, lead)| {
            move |b: &mut Bot| {
                let me = b.w.players[i].body;
                let near = |b: &Bot| {
                    b.w.mushrooms.iter().filter(|m| in_pen(m)).any(|m| {
                        let gap = if dir > 0 { m.body.x - me.right() } else { me.x - m.body.right() };
                        (m.dir > 0.0) != (dir > 0) && gap <= lead as f32
                    })
                };
                if !b.wait_until(900, near) {
                    return false;
                }
                for k in 0..40 {
                    b.step(i, dir_input(dir, k < jf));
                }
                b.settle();
                true
            }
        }),
        move |b| no_deaths(b) && !b.w.mushrooms.iter().any(in_pen),
    );
}

#[test]
fn level_9_can_be_finished() {
    let mut b = Bot::load("09-home-stretch.txt");
    b.settle();
    // P2 stomps the clock mushroom from the first pen wall, then waits by the gate.
    b.walk_to(1, 100.0);
    b.hop(1, 1, 10);
    b.assert_stands_on(1, 256.0);
    level_9_stomp(&mut b, 1, 1, false);
    b.walk_to(1, 186.0);
    b.hop(1, 1, 12);
    b.walk_to(1, 216.0);
    b.assert_stands_on(1, 272.0);
    // P1 holds the pen plate; P2 runs the corridor and climbs the step.
    b.walk_to(0, 100.0);
    b.hop(0, 1, 10);
    b.walk_to(0, 184.0);
    assert!(b.w.gates_open, "{}", b.where_());
    b.walk_to(1, 474.0); // blocked by the step
    b.hop(1, 1, 10);
    b.assert_stands_on(1, 256.0);
    b.hop(1, -1, 25);
    b.assert_stands_on(1, 224.0);
    // P1 steps off so the trapdoor shuts; P2 crosses it and stomps the guard.
    b.walk_to(0, 160.0);
    b.walk_to(1, 404.0); // blocked by the pen wall, standing on the trapdoor
    b.assert_stands_on(1, 224.0);
    b.hop(1, -1, 10);
    b.assert_stands_on(1, 208.0);
    level_9_stomp(&mut b, 1, -1, true);
    assert!(b.w.mushrooms.is_empty() || b.wait_until(30, |b| b.w.mushrooms.is_empty()), "{}", b.where_());
    // P2 holds the upstairs plate while P1 comes through the gate.
    b.walk_to(1, 310.0);
    b.hop(1, -1, 10);
    b.walk_to(1, 264.0);
    assert!(b.w.gates_open, "{}", b.where_());
    b.walk_to(0, 186.0);
    b.hop(0, 1, 12);
    b.walk_to(0, 474.0);
    assert!(b.w.players[0].body.x > 240.0, "P1 still behind the gate: {}", b.where_());
    // P2 becomes the ladder beside the key shelf; P1 climbs up and over the shut trapdoor.
    b.walk_to(1, 282.0); // blocked by the pen wall
    b.hop(1, 1, 10);
    b.walk_to(1, 316.0);
    b.hop(0, 1, 10);
    b.hop(0, -1, 25);
    b.assert_stands_on(0, 224.0);
    b.walk_to(0, 404.0);
    b.hop(0, -1, 10);
    b.walk_to(0, 330.0); // blocked by P2
    b.hop(0, -1, 8);
    b.assert_stands_on(0, 210.0);
    b.walk_to(0, 316.0);
    // Launch: P2 jumps, P1 jumps off P2 on the way up and steers onto the shelf at the top.
    b.first_working(
        (0..10).map(|delay| {
            move |b: &mut Bot| {
                for k in 0..70 {
                    let over = b.w.players[0].body.bottom() < 159.0;
                    let rider = PlayerInput { left: false, right: over, jump: k >= delay && k < delay + 20 };
                    let carrier = PlayerInput { jump: k < 20, ..IDLE };
                    b.step_both(rider, carrier);
                }
                b.settle();
                true
            }
        }),
        |b| no_deaths(b) && b.w.players[0].body.bottom() == 160.0,
    );
    b.walk_to(0, 360.0);
    assert_eq!(b.w.key.holder, Some(0), "{}", b.where_());
    b.walk_to(0, 376.0);
    // Off the shelf onto the pen wall, over the shut trapdoor into the door; P2 follows.
    b.walk_to(0, 456.0);
    b.walk_to(1, 380.0); // blocked by the pen wall
    b.hop(1, 1, 20);
    b.walk_to(1, 440.0);
    b.assert_no_deaths();
    assert!(b.w.door_open, "{}", b.where_());
    b.step_both(IDLE, IDLE);
    assert!(b.w.complete, "{}", b.where_());
}

#[test]
fn level_9_key_needs_two_players() {
    // The guard pen under the key shelf and both pen walls.
    let mut spots: Vec<_> = (0..26).map(|k| (306.0 + k as f32 * 3.0, 224.0)).collect();
    spots.extend([(292.0, 208.0), (300.0, 208.0), (388.0, 208.0), (396.0, 208.0)]);
    solo_never_gets_key("09-home-stretch.txt", (40.0, 272.0), &spots, 1);
    solo_never_gets_key("09-home-stretch.txt", (40.0, 272.0), &spots, -1);
}

// ---- Levels 10-14: the launch (the rider jumps off the carrier at the top of the carrier's jump).

/// P2 stands against the cliff (left face at x = 304), P1 climbs on, and they
/// launch with P1 pressing jump `delay` frames after P2. Then P1 walks to the key.
fn level_10_launch(delay: u32) -> Bot {
    let mut b = Bot::load("10-jump-at-the-top.txt");
    b.settle();
    b.walk_to(1, 304.0); // blocked by the cliff
    b.climb_on(0, 1, 1);
    b.launch(1, 0, 1, delay, 0..90);
    b.walk_to(0, 440.0); // the key, if P1 is up there
    b
}

#[test]
fn level_10_can_be_finished() {
    let mut b = level_10_launch(17);
    assert_eq!(b.w.key.holder, Some(0), "{}", b.where_());
    b.walk_to(1, 24.0);
    b.walk_to(0, 40.0); // off the cliff and into the door
    b.assert_no_deaths();
    assert!(b.w.door_open, "{}", b.where_());
    b.step_both(IDLE, IDLE);
    assert!(b.w.complete, "{}", b.where_());
}

#[test]
fn level_10_key_needs_a_launch_at_the_top() {
    let got = |d: u32| level_10_launch(d).w.key.holder == Some(0);
    let wins: Vec<u32> = (0..=40).filter(|&d| got(d)).collect();
    assert!(wins.iter().all(|&d| d >= 6), "jumping together with the carrier still worked: {wins:?}");
    assert!(wins.len() >= 18, "the timing window is too small: {wins:?}");
}

#[test]
fn level_10_key_needs_two_players() {
    let spots: Vec<_> = (0..60).map(|k| (20.0 + k as f32 * 5.0, 272.0)).collect();
    solo_never_gets_key("10-jump-at-the-top.txt", (40.0, 272.0), &spots, 1);
}

/// P1 stands against the left ledge (right face at x = 96), P2 climbs on and
/// is launched; P2 presses jump `delay` frames after P1.
fn level_11_first_launch(delay: u32) -> Bot {
    let mut b = Bot::load("11-lift-off.txt");
    b.settle();
    b.walk_to(0, 0.0); // blocked by the ledge
    b.climb_on(1, 0, -1);
    b.launch(0, 1, -1, delay, 0..90);
    b
}

#[test]
fn level_11_can_be_finished() {
    let mut b = level_11_first_launch(17);
    b.assert_stands_on(1, 192.0);
    b.walk_to(1, 56.0); // onto the plate: the gate opens
    assert!(b.w.gates_open, "{}", b.where_());
    b.walk_to(0, 344.0); // through the gate onto the right plate
    assert!(b.w.plates_pressed[1], "{}", b.where_());
    b.walk_to(1, 300.0); // down from the ledge and through the gate
    // P1 against the right cliff (left face at x = 384), P2 climbs on, launch.
    b.walk_to(0, 400.0);
    b.climb_on(1, 0, 1);
    b.launch(0, 1, 1, 17, 0..90);
    b.assert_stands_on(1, 192.0);
    b.walk_to(1, 456.0);
    assert_eq!(b.w.key.holder, Some(1), "{}", b.where_());
    b.walk_to(0, 280.0);
    b.walk_to(1, 296.0);
    b.assert_no_deaths();
    assert!(b.w.door_open, "{}", b.where_());
    b.step_both(IDLE, IDLE);
    assert!(b.w.complete, "{}", b.where_());
}

#[test]
fn level_11_plate_needs_a_launch_at_the_top() {
    let up = |d: u32| level_11_first_launch(d).w.players[1].body.bottom() == 192.0;
    let wins: Vec<u32> = (0..=40).filter(|&d| up(d)).collect();
    assert!(wins.iter().all(|&d| d >= 6), "jumping together with the carrier still worked: {wins:?}");
    assert!(wins.len() >= 18, "the timing window is too small: {wins:?}");
}

#[test]
fn level_11_one_player_cannot_pass_the_gate() {
    // The whole floor left of the gate (x = 240), P2 parked by the ledge.
    let spots: Vec<_> = (0..42).map(|k| (114.0 + k as f32 * 3.0, 272.0)).collect();
    solo_never_passes("11-lift-off.txt", (102.0, 272.0), &spots, 240.0 - 12.0);
}

/// From the start floor across the first spikes (x 144-176) onto the island.
/// Take-offs keep a few pixels back: the feet stay low for the first frames.
fn level_12_to_island(b: &mut Bot, i: usize) {
    b.walk_to(i, 134.0);
    b.hop(i, 1, 45);
    b.assert_stands_on(i, 272.0);
}

/// From the island back across the first spikes to the start floor.
fn level_12_off_island(b: &mut Bot, i: usize) {
    b.walk_to(i, 188.0);
    b.hop(i, -1, 45);
    b.assert_stands_on(i, 272.0);
}

#[test]
fn level_12_can_be_finished() {
    let mut b = Bot::load("12-needle.txt");
    b.settle();
    // P2 hops to the island, then to the one safe tile against the needle.
    level_12_to_island(&mut b, 1);
    b.walk_to(1, 196.0);
    b.hop(1, 1, 45);
    b.assert_stands_on(1, 272.0);
    assert_eq!(b.w.players[1].body.x, 244.0, "{}", b.where_());
    // P1 follows and jumps from the island straight onto P2's head.
    level_12_to_island(&mut b, 0);
    b.walk_to(0, 196.0);
    b.hop(0, 1, 45);
    assert!(b.stacked(0, 1), "{}", b.where_());
    b.assert_no_deaths();
    // Launch, and let go of right in time to stay on the one-tile top.
    b.first_working((10..60).map(|steer| move |t: &mut Bot| { t.launch(1, 0, 1, 17, 0..steer); true }), |t| {
        t.w.players[0].body.bottom() == 192.0 && t.w.deaths == [0, 0]
    });
    b.walk_to(0, 264.0); // the key, on the middle of the top
    assert_eq!(b.w.key.holder, Some(0), "{}", b.where_());
    // Back down: P1 onto P2's head, from there to the island, then home.
    b.walk_to(0, 248.0); // just off the needle's left edge, over P2
    assert!(b.stacked(0, 1), "{}", b.where_());
    b.hop(0, -1, 45);
    b.assert_stands_on(0, 272.0);
    level_12_off_island(&mut b, 0);
    b.hop(1, -1, 45);
    b.assert_stands_on(1, 272.0);
    level_12_off_island(&mut b, 1);
    b.walk_to(0, 24.0);
    b.walk_to(1, 40.0);
    b.assert_no_deaths();
    assert!(b.w.door_open, "{}", b.where_());
    b.step_both(IDLE, IDLE);
    assert!(b.w.complete, "{}", b.where_());
}

#[test]
fn level_12_key_needs_two_players() {
    let mut spots: Vec<_> = (0..20).map(|k| (40.0 + k as f32 * 5.0, 272.0)).collect();
    spots.extend((0..6).map(|k| (184.0 + k as f32 * 3.0, 272.0)));
    spots.push((250.0, 272.0));
    solo_never_gets_key("12-needle.txt", (24.0, 272.0), &spots, 1);
}

/// P2 under the hatch (x 128-160) with P1 on its head.
fn level_13_stacked_under_hatch() -> Bot {
    let mut b = Bot::load("13-clockwork-hatch.txt");
    b.settle();
    b.walk_to(1, 144.0);
    b.climb_on(0, 1, 1);
    let x = b.w.players[0].body.x;
    assert!((128.0..=148.0).contains(&x), "P1 not under the hatch: {}", b.where_());
    b
}

/// Launches as soon as the clock opens the hatch; P1 steers right once it is
/// through. True if P1 ends up on top of the slab.
fn level_13_launch_through_hatch(b: &mut Bot) -> bool {
    assert!(b.wait_until(900, |t| !t.w.gates_open));
    assert!(b.wait_until(900, |t| t.w.gates_open));
    b.first_working((18..40).map(|s| move |t: &mut Bot| { t.launch(1, 0, 1, 17, s..90); true }), |t| {
        t.w.players[0].body.bottom() == 192.0 && t.w.deaths == [0, 0]
    });
    true
}

#[test]
fn level_13_can_be_finished() {
    let mut b = level_13_stacked_under_hatch();
    level_13_launch_through_hatch(&mut b);
    // Up the key shelf (x 208-288, top 160) for the key.
    b.walk_to(0, 186.0);
    b.hop(0, 1, 20);
    b.assert_stands_on(0, 160.0);
    b.walk_to(0, 248.0);
    assert_eq!(b.w.key.holder, Some(0), "{}", b.where_());
    // Past the mushroom (or onto it) and down the hole into the door room.
    b.first_working((0..400).step_by(10).map(|wait| move |t: &mut Bot| {
        t.walk_to(0, 330.0);
        for _ in 0..wait { t.w.step([IDLE, IDLE]); }
        t.hop(0, 1, 30);
        t.walk_to(0, 432.0);
        true
    }), |t| t.w.deaths == [0, 0] && t.w.players[0].body.bottom() == 272.0 && t.cx(0) > 400.0);
    // P2 waits at the floor gate for the clock, then walks through.
    b.walk_to(1, 330.0);
    assert!(b.wait_until(900, |t| t.w.gates_open));
    b.walk_to(0, 488.0);
    b.walk_to(1, 472.0);
    b.assert_no_deaths();
    assert!(b.w.door_open, "{}", b.where_());
    b.step_both(IDLE, IDLE);
    assert!(b.w.complete, "{}", b.where_());
}

#[test]
fn level_13_closed_hatch_stops_the_launch() {
    let mut b = level_13_stacked_under_hatch();
    // Right after the hatch closes, launch: it stays shut until the rider falls back.
    assert!(b.wait_until(900, |t| t.w.gates_open));
    assert!(b.wait_until(900, |t| !t.w.gates_open));
    for delay in 0..30 {
        let mut t = b.clone();
        t.launch(1, 0, 1, delay, 25..90);
        assert!(t.w.players[0].body.bottom() > 200.0, "got through a shut hatch (delay {delay}): {}", t.where_());
    }
}

#[test]
fn level_13_key_needs_two_players() {
    let mut spots: Vec<_> = (0..40).map(|k| (24.0 + k as f32 * 7.0, 272.0)).collect();
    spots.extend((0..12).map(|k| (350.0 + k as f32 * 12.0, 272.0)));
    solo_never_gets_key("13-clockwork-hatch.txt", (40.0, 272.0), &spots, 1);
}

fn level_14_mushroom_alive(b: &Bot, near_x: f32) -> bool {
    b.w.mushrooms.iter().any(|m| m.alive() && (m.body.center_x() - near_x).abs() < 120.0 && m.body.y > 200.0)
}

/// P2 stomps the ground mushroom, P2 stands against the tower (face x = 160),
/// P1 climbs on and is launched up.
fn level_14_first_launch() -> Bot {
    let mut b = Bot::load("14-home-tower.txt");
    b.settle();
    b.first_working((0..200).step_by(4).map(|wait| move |t: &mut Bot| {
        for _ in 0..wait { t.w.step([IDLE, IDLE]); }
        t.hop(1, 1, 30);
        true
    }), |t| t.w.deaths == [0, 0] && !level_14_mushroom_alive(t, 80.0));
    b.walk_to(1, 160.0); // blocked by the tower
    b.walk_to(0, 100.0);
    b.climb_on(0, 1, 1);
    b.launch(1, 0, 1, 17, 0..90);
    b.assert_no_deaths();
    b
}

/// Climbs player `i` out of the stair shaft onto the tower floor (top 192):
/// shaft floor (272) -> lower step (240) -> upper step (208) -> tower floor.
fn level_14_climb_shaft(b: &mut Bot, i: usize) {
    for _ in 0..4 {
        match b.w.players[i].body.bottom() {
            272.0 => b.hop(i, 1, 15),
            240.0 => b.hop(i, -1, 25),
            208.0 => b.hop(i, 1, 25),
            _ => break,
        }
    }
    b.assert_stands_on(i, 192.0);
}

#[test]
fn level_14_can_be_finished() {
    let mut b = level_14_first_launch();
    // P1 is up: on the tower's edge, or down in the stair shaft.
    assert!(b.w.players[0].body.bottom() < 272.0 || b.cx(0) > 176.0, "P1 not up: {}", b.where_());
    if b.w.players[0].body.bottom() == 192.0 && b.cx(0) < 176.0 {
        b.walk_to(0, 184.0); // off the edge column into the shaft
    }
    level_14_climb_shaft(&mut b, 0);
    b.walk_to(0, 232.0); // the plate: the shaft gate opens
    assert!(b.w.gates_open, "{}", b.where_());
    // P2 walks through the gate into the shaft.
    b.walk_to(1, 200.0);
    b.assert_stands_on(1, 272.0);
    // P1 goes ahead to the roof wall (face at x = 320) to carry.
    b.walk_to(0, 330.0);
    level_14_climb_shaft(&mut b, 1);
    b.climb_on(1, 0, 1);
    // Launch onto the roof when its mushroom is out of the way.
    b.first_working((0..400).step_by(10).map(|wait| move |t: &mut Bot| {
        for _ in 0..wait { t.w.step([IDLE, IDLE]); }
        t.launch(0, 1, 1, 17, 0..30);
        true
    }), |t| t.w.deaths == [0, 0] && t.w.players[1].body.bottom() == 112.0);
    // Over the spikes, past (or onto) the mushroom, to the key.
    b.first_working((0..400).step_by(10).map(|wait| move |t: &mut Bot| {
        for _ in 0..wait { t.w.step([IDLE, IDLE]); }
        t.walk_to(1, 350.0); // a few pixels back from the spikes (x 368-400)
        t.hop(1, 1, 45);
        t.walk_to(1, 488.0);
        true
    }), |t| t.w.deaths == [0, 0] && t.w.key.holder == Some(1));
    // Down to the door on the tower floor.
    b.walk_to(0, 262.0);
    b.first_working((0..400).step_by(10).map(|wait| move |t: &mut Bot| {
        for _ in 0..wait { t.w.step([IDLE, IDLE]); }
        t.walk_to(1, 410.0); // back over the roof spikes
        t.hop(1, -1, 45);
        t.walk_to(1, 280.0); // off the roof and into the door
        true
    }), |t| t.w.deaths == [0, 0] && t.w.door_open);
    b.step_both(IDLE, IDLE);
    assert!(b.w.complete, "{}", b.where_());
}

#[test]
fn level_14_key_needs_two_players() {
    // Anywhere on the ground in front of the tower (the mushroom may get in the way).
    let spots: Vec<_> = (0..24).map(|k| (24.0 + k as f32 * 5.0, 272.0)).collect();
    solo_never_gets_key("14-home-tower.txt", (40.0, 272.0), &spots, 1);
}

/// Alive mushrooms whose left edge is in `xs`.
fn mushrooms_in(b: &Bot, xs: Range<f32>) -> usize {
    b.w.mushrooms.iter().filter(|m| m.alive() && xs.contains(&m.body.x)).count()
}

/// Player `i` jumps `dir` from where it stands, holding jump 1-45 frames
/// (steering from the start, or from up to 12 frames in; or after a run-up
/// of up to 16 frames, off the edge within the grace frames), and keeps the
/// first jump that lands it alive on `top` with its centre in `land`.
fn jump_onto(b: &mut Bot, i: usize, dir: i8, top: f32, land: Range<f32>) {
    let standing = (0..=12).flat_map(|from| (from + 1..=45).map(move |f| (0, f, from)));
    let running = (1..=16).flat_map(|pre| (1..=45).map(move |f| (pre, f, 0)));
    b.first_working(
        standing.chain(running).map(|(pre, f, from)| move |t: &mut Bot| {
            for _ in 0..pre {
                t.step(i, dir_input(dir, false));
            }
            t.hop_late(i, dir, f, from);
            true
        }),
        move |t| {
            let p = &t.w.players[i];
            no_deaths(t) && p.on_ground && p.body.bottom() == top && land.contains(&p.body.center_x())
        },
    );
}

/// Player `i` waits until a mushroom in `xs` walks towards it to within
/// `lead` px, then hops (`dir`, held `frames`); keeps the first timing that
/// squashes one of them without anyone dying.
fn stomp_one(b: &mut Bot, i: usize, dir: i8, xs: Range<f32>) {
    let before = mushrooms_in(b, xs.clone());
    let tries = [4u32, 6, 8, 10, 12, 16, 20].into_iter().flat_map(|f| (0..48).step_by(2).map(move |lead| (f, lead)));
    let xs2 = xs.clone();
    b.first_working(
        tries.map(|(frames, lead)| {
            let xs = xs.clone();
            move |t: &mut Bot| {
                let near = |t: &Bot| {
                    let me = t.w.players[i].body;
                    t.w.mushrooms.iter().any(|m| {
                        let ahead = m.body.x >= me.x;
                        let gap = if ahead { m.body.x - me.right() } else { me.x - m.body.right() };
                        m.alive() && xs.contains(&m.body.x) && ahead == (m.dir < 0.0) && gap <= lead as f32
                    })
                };
                if !t.wait_until(1200, near) {
                    return false;
                }
                t.hop(i, dir, frames);
                t.wait_until(25, |_| false); // the squashed one disappears
                true
            }
        }),
        move |t| no_deaths(t) && mushrooms_in(t, xs2.clone()) < before,
    );
}

const L15: &str = "15-mushroom-valley.txt";

#[test]
fn level_15_can_be_finished() {
    let mut b = Bot::load(L15);
    b.settle();
    // Screen 1: P2 clears the mushrooms on islands A, B and C; P1 follows.
    b.walk_to(1, 150.0); // blocked by island A
    assert!(b.wait_until(900, |t| t.w.mushrooms.iter().any(|m| m.alive() && m.body.x > 180.0 && m.body.x < 208.0 && m.dir > 0.0)));
    jump_onto(&mut b, 1, 1, 256.0, 144.0..180.0);
    if mushrooms_in(&b, 144.0..208.0) > 0 {
        stomp_one(&mut b, 1, 0, 144.0..208.0);
    }
    b.walk_to(1, 202.0);
    assert!(b.wait_until(900, |t| t.w.mushrooms.iter().any(|m| m.alive() && m.body.x > 300.0 && m.dir > 0.0)));
    jump_onto(&mut b, 1, 1, 256.0, 256.0..300.0);
    stomp_one(&mut b, 1, 0, 256.0..336.0);
    b.walk_to(1, 330.0);
    assert!(b.wait_until(900, |t| t.w.mushrooms.iter().any(|m| m.alive() && m.body.x > 415.0 && m.dir > 0.0)));
    jump_onto(&mut b, 1, 1, 256.0, 384.0..420.0);
    if mushrooms_in(&b, 384.0..448.0) > 0 {
        stomp_one(&mut b, 1, 0, 384.0..448.0);
    }
    for i in [1, 0] {
        if i == 0 {
            b.walk_to(0, 150.0);
            jump_onto(&mut b, 0, 1, 256.0, 150.0..208.0);
            b.walk_to(0, 202.0);
            jump_onto(&mut b, 0, 1, 256.0, 256.0..336.0);
            b.walk_to(0, 330.0);
            jump_onto(&mut b, 0, 1, 256.0, 384.0..448.0);
        }
        b.walk_to(i, 442.0);
        jump_onto(&mut b, i, 1, 272.0, 496.0..560.0);
        b.walk_to(i, 548.0);
    }
    assert_eq!(b.w.respawn_flag, Some(0), "flag 1: {}", b.where_());
    // Screen 2: over the spikes; P2 launches P1 onto the cliff (4 tiles: a launch, not a stack).
    for i in [1, 0] {
        b.walk_to(i, 566.0);
        jump_onto(&mut b, i, 1, 272.0, 608.0..640.0);
        b.walk_to(i, 650.0); // P2: against the gate
    }
    b.climb_on(0, 1, 1);
    let tries = (8..27).flat_map(|delay| (10..60).step_by(4).map(move |steer| (delay, steer)));
    b.first_working(
        tries.map(|(delay, steer)| move |t: &mut Bot| {
            t.launch(1, 0, 1, delay, 0..steer);
            true
        }),
        |t| no_deaths(t) && t.w.players[0].body.bottom() == 208.0,
    );
    // P1 holds the gate open from the plate; P2 goes into the tunnel and
    // squashes the mushroom in it from the bump.
    b.walk_to(0, 760.0);
    assert!(b.w.gates_open, "{}", b.where_());
    b.walk_to(1, 700.0); // blocked by the bump
    jump_onto(&mut b, 1, 1, 256.0, 698.0..726.0);
    stomp_one(&mut b, 1, 1, 720.0..880.0);
    // Off the plate (the gate shuts behind P2), down to the tunnel exit, over the stair.
    b.walk_to(0, 856.0);
    b.walk_to(1, 870.0);
    b.assert_no_deaths();
    for i in [1, 0] {
        b.walk_to(i, 874.0);
        jump_onto(&mut b, i, 1, 240.0, 880.0..912.0);
        b.walk_to(i, if i == 1 { 990.0 } else { 970.0 });
    }
    assert!(!b.w.gates_open, "{}", b.where_());
    assert_eq!(b.w.respawn_flag, Some(1), "flag 2: {}", b.where_());
    // Screen 3: the spike run. P2 goes first and squashes the mushroom on the third platform.
    for i in [1, 0] {
        b.walk_to(i, 1016.0);
        jump_onto(&mut b, i, 1, 240.0, 1056.0..1088.0);
        b.walk_to(i, 1082.0);
        jump_onto(&mut b, i, 1, 224.0, 1136.0..1168.0);
        b.walk_to(i, 1162.0);
        if mushrooms_in(&b, 1200.0..1280.0) > 0 {
            assert!(b.wait_until(900, |t| t.w.mushrooms.iter().any(|m| m.alive() && m.body.x > 1250.0 && m.dir > 0.0)));
        }
        jump_onto(&mut b, i, 1, 224.0, 1216.0..1250.0);
        if mushrooms_in(&b, 1200.0..1280.0) > 0 {
            stomp_one(&mut b, i, 0, 1200.0..1280.0);
        }
        b.walk_to(i, 1274.0);
        jump_onto(&mut b, i, 1, 240.0, 1328.0..1360.0);
        b.walk_to(i, if i == 1 { 1402.0 } else { 1380.0 }); // P2 against the bump
    }
    assert_eq!(b.w.respawn_flag, Some(2), "flag 3: {}", b.where_());
    // The pen: P2 squashes its mushroom from the bump, then is the launcher at the pillar.
    jump_onto(&mut b, 1, 1, 256.0, 1402.0..1430.0);
    while mushrooms_in(&b, 1424.0..1488.0) > 0 {
        stomp_one(&mut b, 1, 1, 1424.0..1488.0);
        b.walk_to(1, 1416.0); // back on the bump
    }
    b.walk_to(1, 1490.0); // against the pillar
    b.walk_to(0, 1402.0);
    jump_onto(&mut b, 0, 1, 256.0, 1402.0..1430.0);
    b.climb_on(0, 1, 1);
    let tries = (8..27).flat_map(|delay| (10..60).step_by(4).map(move |steer| (delay, steer)));
    b.first_working(
        tries.map(|(delay, steer)| move |t: &mut Bot| {
            t.launch(1, 0, 1, delay, 0..steer);
            true
        }),
        |t| no_deaths(t) && t.w.players[0].body.bottom() == 192.0,
    );
    b.walk_to(0, 1512.0);
    assert_eq!(b.w.key.holder, Some(0), "{}", b.where_());
    // Home: back over the bump and the spike run, the stair, the cliff and the islands.
    b.walk_to(0, 1440.0);
    for i in [1, 0] {
        b.walk_to(i, 1430.0); // against the bump
        jump_onto(&mut b, i, -1, 272.0, 1360.0..1408.0);
        b.walk_to(i, 1369.0); // clear of the platform above
        jump_onto(&mut b, i, -1, 240.0, 1328.0..1360.0);
        b.walk_to(i, 1334.0);
        jump_onto(&mut b, i, -1, 224.0, 1216.0..1280.0);
        b.walk_to(i, 1222.0);
        jump_onto(&mut b, i, -1, 224.0, 1136.0..1168.0);
        b.walk_to(i, 1142.0);
        jump_onto(&mut b, i, -1, 240.0, 1056.0..1088.0);
        b.walk_to(i, 1062.0);
        jump_onto(&mut b, i, -1, 272.0, 960.0..1024.0);
        b.walk_to(i, 990.0);
    }
    for i in [1, 0] {
        b.walk_to(i, 918.0); // against the stair
        jump_onto(&mut b, i, -1, 240.0, 880.0..912.0);
        b.walk_to(i, 886.0);
        jump_onto(&mut b, i, -1, 208.0, 760.0..848.0);
        b.walk_to(i, 620.0); // over the plate and off the cliff
    }
    for i in [1, 0] {
        b.walk_to(i, 622.0);
        jump_onto(&mut b, i, -1, 272.0, 500.0..576.0);
        b.walk_to(i, 502.0);
        jump_onto(&mut b, i, -1, 256.0, 384.0..448.0);
        b.walk_to(i, 390.0);
        jump_onto(&mut b, i, -1, 256.0, 256.0..336.0);
        b.walk_to(i, 262.0);
        jump_onto(&mut b, i, -1, 256.0, 144.0..208.0);
        b.walk_to(i, if i == 1 { 100.0 } else { 130.0 });
    }
    assert_eq!(b.w.respawn_flag, Some(0), "flag 1 again: {}", b.where_());
    b.walk_to(1, 40.0); // P2: far side of the door
    b.walk_to(0, 56.0);
    b.assert_no_deaths();
    assert!(b.w.door_open, "{}", b.where_());
    b.step_both(IDLE, IDLE);
    assert!(b.w.complete, "{}", b.where_());
}

#[test]
fn level_15_cliff_needs_a_launch() {
    // The floor in front of the gate, and P2's head next to it (a stack is a tile short).
    let mut spots: Vec<_> = (0..8).map(|k| (614.0 + k as f32 * 3.0, 272.0)).collect();
    spots.extend((0..5).map(|k| (644.0 + k as f32 * 3.0, 258.0)));
    solo_never_passes(L15, (650.0, 272.0), &spots, 656.0);
}

#[test]
fn level_15_key_needs_a_launch() {
    // The pen (mushrooms gone), the bump, and P2's head at the foot of the pillar.
    let mut base = Bot::load(L15);
    base.w.mushrooms.clear();
    let mut spots: Vec<_> = (0..14).map(|k| (1430.0 + k as f32 * 3.0, 272.0)).collect();
    spots.extend((0..4).map(|k| (1410.0 + k as f32 * 3.0, 256.0)));
    spots.extend((0..5).map(|k| (1476.0 + k as f32 * 3.0, 258.0)));
    solo_never_gets_key_in(base, (1482.0, 272.0), &spots, 1);
}

const L16: &str = "16-long-way-home.txt";

/// Waits until an alive mushroom in `xs` is right of `x`, walking right.
fn wait_mushroom_away(b: &mut Bot, xs: Range<f32>, x: f32) {
    if mushrooms_in(b, xs.clone()) > 0 {
        let away = |t: &Bot| t.w.mushrooms.iter().any(|m| m.alive() && xs.contains(&m.body.x) && m.body.x > x && m.dir > 0.0);
        assert!(b.wait_until(1200, away), "mushroom never went away: {}", b.where_());
    }
}

#[test]
fn level_16_can_be_finished() {
    let mut b = Bot::load(L16);
    b.settle();
    // Screen 1: up and down the islands. P2 squashes the mushrooms on B and D;
    // the two leapfrog so they stay on one screen.
    b.walk_to(1, 138.0); // against A
    jump_onto(&mut b, 1, 1, 256.0, 144.0..192.0);
    b.walk_to(1, 186.0);
    wait_mushroom_away(&mut b, 240.0..304.0, 280.0);
    jump_onto(&mut b, 1, 1, 240.0, 240.0..280.0);
    if mushrooms_in(&b, 240.0..304.0) > 0 {
        stomp_one(&mut b, 1, 0, 240.0..304.0);
    }
    b.walk_to(1, 298.0);
    jump_onto(&mut b, 1, 1, 224.0, 352.0..400.0);
    b.walk_to(1, 394.0);
    wait_mushroom_away(&mut b, 464.0..528.0, 500.0);
    jump_onto(&mut b, 1, 1, 224.0, 464.0..500.0);
    if mushrooms_in(&b, 464.0..528.0) > 0 {
        stomp_one(&mut b, 1, 0, 464.0..528.0);
    }
    b.walk_to(0, 138.0);
    jump_onto(&mut b, 0, 1, 256.0, 144.0..192.0);
    b.walk_to(0, 186.0);
    jump_onto(&mut b, 0, 1, 240.0, 240.0..304.0);
    b.walk_to(0, 298.0);
    jump_onto(&mut b, 0, 1, 224.0, 352.0..400.0);
    b.walk_to(0, 394.0);
    for i in [1, 0] {
        b.walk_to(i, 522.0);
        jump_onto(&mut b, i, 1, 240.0, 576.0..624.0);
        b.walk_to(i, if i == 1 { 762.0 } else { 670.0 }); // P2: at the shut gate
        if i == 1 {
            jump_onto(&mut b, 0, 1, 224.0, 464.0..528.0); // P1 over the wide pit onto D
        }
    }
    b.assert_no_deaths();
    assert_eq!(b.w.respawn_flag, Some(0), "flag 1: {}", b.where_());
    // Screen 2, the relay gate: P1 holds plate A, P2 goes through, clears the
    // pen, and holds plate B for P1.
    b.walk_to(0, 712.0);
    assert!(b.w.gates_open, "{}", b.where_());
    b.walk_to(1, 794.0); // through the gate, against the bump
    jump_onto(&mut b, 1, 1, 256.0, 794.0..822.0);
    while mushrooms_in(&b, 816.0..896.0) > 0 {
        let on_bump = b.w.players[1].body.bottom() == 256.0;
        stomp_one(&mut b, 1, if on_bump { 1 } else { 0 }, 816.0..896.0);
    }
    b.walk_to(1, 890.0);
    jump_onto(&mut b, 1, 1, 256.0, 890.0..918.0);
    b.walk_to(1, 920.0);
    jump_onto(&mut b, 1, 1, 272.0, 964.0..1000.0);
    b.walk_to(1, 984.0); // plate B
    b.walk_to(0, 794.0); // P1 through the gate ...
    b.walk_to(1, 1040.0); // ... and P2 lets it shut
    assert!(!b.w.gates_open, "{}", b.where_());
    jump_onto(&mut b, 0, 1, 256.0, 794.0..822.0);
    b.walk_to(0, 890.0);
    jump_onto(&mut b, 0, 1, 256.0, 890.0..918.0);
    b.walk_to(0, 920.0);
    jump_onto(&mut b, 0, 1, 272.0, 964.0..1000.0);
    b.walk_to(0, 1016.0);
    b.assert_no_deaths();
    assert_eq!(b.w.respawn_flag, Some(1), "flag 2: {}", b.where_());
    // Screen 3: P2 launches P1 over the gate column onto the tower; P1's plate
    // lets P2 up the stairs behind the gate.
    b.walk_to(1, 1066.0); // against the gate column
    b.climb_on(0, 1, 1);
    let tries = (8..27).flat_map(|delay| (10..70).step_by(4).map(move |steer| (delay, steer)));
    b.first_working(
        tries.map(|(delay, steer)| move |t: &mut Bot| {
            t.launch(1, 0, 1, delay, 0..steer);
            true
        }),
        |t| no_deaths(t) && t.w.players[0].body.bottom() == 208.0, // the top stair
    );
    jump_onto(&mut b, 0, 1, 192.0, 1120.0..1180.0);
    b.walk_to(0, 1176.0); // plate T
    assert!(b.w.gates_open, "{}", b.where_());
    b.walk_to(1, 1082.0); // through the gate column, against the stair
    jump_onto(&mut b, 1, 1, 240.0, 1082.0..1110.0);
    jump_onto(&mut b, 1, 1, 208.0, 1098.0..1126.0);
    jump_onto(&mut b, 1, 1, 192.0, 1120.0..1160.0);
    // P1 squashes the bridge mushrooms: the first from the tower's edge.
    b.walk_to(0, 1210.0);
    assert!(!b.w.gates_open, "{}", b.where_());
    while mushrooms_in(&b, 1216.0..1472.0) > 0 {
        let on_tower = b.w.players[0].body.bottom() == 192.0;
        stomp_one(&mut b, 0, if on_tower { 1 } else { 0 }, 1216.0..1472.0);
    }
    b.walk_to(0, 1550.0);
    b.walk_to(1, 1530.0);
    b.assert_no_deaths();
    assert_eq!(b.w.respawn_flag, Some(2), "flag 3: {}", b.where_());
    // Screen 4: P1 clears the pen and becomes the launcher on the pillar in the
    // spike pool; only a launch from up there reaches the key shelf.
    b.walk_to(0, 1578.0); // against the bump
    jump_onto(&mut b, 0, 1, 256.0, 1578.0..1606.0);
    while mushrooms_in(&b, 1600.0..1680.0) > 0 {
        let on_bump = b.w.players[0].body.bottom() == 256.0;
        stomp_one(&mut b, 0, if on_bump { 1 } else { 0 }, 1600.0..1680.0);
    }
    for i in [0, 1] {
        if i == 1 {
            b.walk_to(1, 1578.0);
            jump_onto(&mut b, 1, 1, 256.0, 1578.0..1606.0);
        }
        b.walk_to(i, 1674.0); // against the second bump
        jump_onto(&mut b, i, 1, 256.0, 1674.0..1702.0);
        b.walk_to(i, 1720.0);
        if i == 0 {
            jump_onto(&mut b, 0, 1, 240.0, 1770.0..1792.0);
            b.walk_to(0, 1784.0); // right end of the pillar
        } else {
            jump_onto(&mut b, 1, 1, 240.0, 1760.0..1778.0);
        }
    }
    b.climb_on(1, 0, 1);
    // Steer right only near the top, or the rider bumps into the shelf from below.
    let tries = (8..27).flat_map(|delay| (10..60).step_by(2).map(move |start| (delay, start)));
    b.first_working(
        tries.map(|(delay, start)| move |t: &mut Bot| {
            t.launch(0, 1, 1, delay, start..90);
            true
        }),
        |t| no_deaths(t) && t.w.players[1].body.bottom() == 160.0,
    );
    b.walk_to(1, 1832.0);
    assert_eq!(b.w.key.holder, Some(1), "{}", b.where_());
    b.walk_to(1, 1900.0); // off the shelf
    jump_onto(&mut b, 0, 1, 272.0, 1830.0..1880.0);
    // Home with the key (P2). Over the pillar and the pen.
    for i in [0, 1] {
        b.walk_to(i, 1830.0);
        jump_onto(&mut b, i, -1, 240.0, 1760.0..1792.0);
        jump_onto(&mut b, i, -1, 272.0, 1700.0..1724.0);
        b.walk_to(i, 1702.0); // against the second bump
        jump_onto(&mut b, i, -1, 256.0, 1674.0..1702.0);
        b.walk_to(i, 1606.0); // across the pen, against the first bump
        jump_onto(&mut b, i, -1, 256.0, 1578.0..1606.0);
        b.walk_to(i, if i == 0 { 1530.0 } else { 1550.0 });
    }
    // Up the step and the bridge to the tower; then over the stairs to the gate column and down.
    for i in [0, 1] {
        b.walk_to(i, 1494.0); // against the step
        jump_onto(&mut b, i, -1, 240.0, 1466.0..1494.0);
        jump_onto(&mut b, i, -1, 208.0, 1216.0..1470.0);
        b.walk_to(i, 1222.0); // against the tower
        jump_onto(&mut b, i, -1, 192.0, 1120.0..1216.0);
        b.walk_to(i, if i == 0 { 1126.0 } else { 1150.0 }); // short of plate T
    }
    for i in [0, 1] {
        jump_onto(&mut b, i, -1, 192.0, 1066.0..1094.0); // the gate column
        b.walk_to(i, if i == 0 { 966.0 } else { 1040.0 });
    }
    // The relay gate again, from the right: P2 on plate B, P1 through to plate A.
    b.walk_to(1, 984.0);
    assert!(b.w.gates_open, "{}", b.where_());
    jump_onto(&mut b, 0, -1, 256.0, 890.0..918.0); // over the spikes onto the bump
    b.walk_to(0, 830.0); // across the pen, against the first bump
    jump_onto(&mut b, 0, -1, 256.0, 794.0..822.0);
    b.walk_to(0, 712.0); // through the gate onto plate A
    b.walk_to(1, 966.0);
    jump_onto(&mut b, 1, -1, 256.0, 890.0..918.0);
    b.walk_to(1, 830.0);
    jump_onto(&mut b, 1, -1, 256.0, 794.0..822.0);
    b.walk_to(1, 740.0); // through the gate
    b.walk_to(0, 650.0);
    b.walk_to(1, 680.0);
    assert!(!b.w.gates_open, "{}", b.where_());
    // Screen 1 backwards, leapfrogging: P1 to B, P2 to D, P1 home, P2 home.
    let islands = [(630.0, 240.0, 576.0..624.0), (582.0, 224.0, 464.0..528.0), (470.0, 224.0, 352.0..400.0),
        (358.0, 240.0, 240.0..304.0), (246.0, 256.0, 144.0..192.0)];
    let hops = |b: &mut Bot, i: usize, from: usize, to: usize| {
        for (x, top, land) in &islands[from..to] {
            b.walk_to(i, *x);
            jump_onto(b, i, -1, *top, land.clone());
        }
    };
    hops(&mut b, 0, 0, 4);
    hops(&mut b, 1, 0, 2);
    hops(&mut b, 0, 4, 5);
    b.walk_to(0, 40.0); // the far side of the door
    hops(&mut b, 1, 2, 5);
    b.walk_to(1, 56.0);
    b.assert_no_deaths();
    assert!(b.w.door_open, "{}", b.where_());
    b.step_both(IDLE, IDLE);
    assert!(b.w.complete, "{}", b.where_());
}

#[test]
fn level_16_relay_gate_needs_two_players() {
    // The floor from flag 1 to the gate, plate A included; P2 waits on island E.
    let spots: Vec<_> = (0..44).map(|k| (632.0 + k as f32 * 3.0, 272.0)).collect();
    solo_never_passes(L16, (600.0, 240.0), &spots, 768.0);
}

#[test]
fn level_16_tower_needs_a_launch() {
    // The floor in front of the gate column, and P2's head next to it.
    let mut spots: Vec<_> = (0..9).map(|k| (1030.0 + k as f32 * 3.0, 272.0)).collect();
    spots.extend((0..5).map(|k| (1060.0 + k as f32 * 3.0, 258.0)));
    solo_never_passes(L16, (1066.0, 272.0), &spots, 1072.0);
}

#[test]
fn level_16_key_needs_a_launch_from_the_pillar() {
    // P2 stands on the pillar. Tried: the floor left of the pool, the pillar,
    // P2's head (jumping right), and the floor under the shelf (jumping left).
    let mut base = Bot::load(L16);
    base.w.mushrooms.clear();
    let mut spots: Vec<_> = (0..8).map(|k| (1700.0 + k as f32 * 3.0, 272.0)).collect();
    spots.extend((0..3).map(|k| (1766.0 + k as f32 * 2.0, 240.0)));
    spots.extend((0..5).map(|k| (1778.0 + k as f32 * 3.0, 226.0)));
    solo_never_gets_key_in(base.clone(), (1784.0, 240.0), &spots, 1);
    let under: Vec<_> = (0..20).map(|k| (1830.0 + k as f32 * 4.0, 272.0)).collect();
    solo_never_gets_key_in(base, (1784.0, 240.0), &under, -1);
}
