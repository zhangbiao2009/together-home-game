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

/// Plain walking (0), then jumps held for 1, 3, ... 45 frames.
fn jump_lengths() -> impl Iterator<Item = u32> {
    std::iter::once(0).chain((1..=45).step_by(2))
}

/// Player 1 alone (player 2 parked far away at `park`: centre x, feet y)
/// walks and tries every jump from every spot in `spots` (centre x, feet y);
/// none may reach the key.
fn solo_never_gets_key(file: &str, park: (f32, f32), spots: &[(f32, f32)], dir: i8) {
    let mut base = Bot::load(file);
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
