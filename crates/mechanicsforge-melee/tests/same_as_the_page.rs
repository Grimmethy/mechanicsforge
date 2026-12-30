//! `answers.txt` holds what the playable page (code-characters, viewer/rules.mjs) answers. These rules must say the same.
use mechanicsforge_melee::{Fighter, Rules, Side};

fn rules() -> Rules {
    Rules::from_toml(include_str!("../../../packs/melee/melee.toml")).expect("the pack reads")
}

fn near(a: f64, b: f64, line: &str) {
    assert!((a - b).abs() < 1e-9, "{line}: got {a}");
}

#[test]
fn every_answer_is_the_same_as_on_the_page() {
    let r = rules();
    let mut count = 0;
    for line in include_str!("answers.txt").lines() {
        let mut words = line.split(' ');
        let what = words.next().unwrap();
        let v: Vec<f64> = words.map(|w| w.parse().unwrap()).collect();
        match what {
            "timing" => near(r.timing(v[0]), v[1], line),
            "power" => near(r.power(v[0]), v[1], line),
            "force" => near(r.force(v[0], v[1], v[2]), v[3], line),
            "breathe" => {
                let (air, rest) = r.breathe(v[0], v[1], v[2], v[3] == 1.0, r.breath.back_per_s);
                near(air, v[4], line);
                near(rest, v[5], line);
            }
            "touches" => assert_eq!(r.touches([v[0], v[1], v[2]], [v[3], v[4], v[5]], [v[6], v[7]], v[8]), v[9] == 1.0, "{line}"),
            "attack" => {
                let mut d20 = vec![v[2] as u32, v[3] as u32].into_iter();
                let mut dice = vec![v[4] as u32, v[5] as u32].into_iter();
                let by = Fighter { armour: 13, to_hit: 4, sides: 6, bonus: 2 };
                let b = r.attack(&by, 15, v[0] == 1.0, v[1], &mut |n| if n == 20 { d20.next().unwrap() } else { dice.next().unwrap() });
                assert_eq!((b.critical, b.clean, f64::from(b.damage)), (v[6] == 1.0, v[7] == 1.0, v[8]), "{line}");
            }
            "sight" => near(r.sight(v[0] as i32), v[1], line),
            "parried" => assert_eq!(r.parried(v[0]), v[1] == 1.0, "{line}"),
            other => panic!("unknown line {other}"),
        }
        count += 1;
    }
    assert_eq!(count, 386);
}

#[test]
fn only_the_matching_guard_stops_a_swing_and_not_behind_your_back() {
    let r = rules();
    let all = [Side::Right, Side::Left, Side::High];
    for from in all {
        for guard in all {
            assert_eq!(r.guarded(guard, from, 0.0), guard == from.guard());
        }
        assert!(!r.guarded(from.guard(), from, 3.0));
    }
}

#[test]
fn hooble_and_a_goblin_come_out_of_the_pack() {
    let r = rules();
    assert_eq!(r.fighter("gnome", "tulip", 13), Some(Fighter { armour: 13, to_hit: 4, sides: 6, bonus: 2 }));
    assert_eq!(r.fighter("goblin", "sword", 13).unwrap().bonus, 2);
    assert_eq!(r.fighter("goblin", "club", 13).unwrap().bonus, -1);
    assert_eq!(r.fighter("gnome", "cannon", 13), None);
}

/// Dice that fall as told.
fn fall(list: &'static [u32]) -> impl FnMut(u32) -> u32 {
    let mut left = list.iter();
    move |_| *left.next().expect("no more dice than this")
}

#[test]
fn a_rolled_one_is_never_clean_and_a_touch_always_costs_one() {
    let r = rules();
    let sure = Fighter { armour: 13, to_hit: 30, sides: 6, bonus: 2 };
    let b = r.attack(&sure, 10, false, 1.0, &mut fall(&[1]));
    assert_eq!((b.clean, b.damage), (false, 1));
    let weak = Fighter { armour: 13, to_hit: 5, sides: 4, bonus: -3 };
    let b = r.attack(&weak, 10, false, 0.6, &mut fall(&[15, 1]));
    assert_eq!((b.clean, b.damage), (true, 1));
}

#[test]
fn a_weapon_buried_in_the_ground_touches_nobody() {
    let r = rules();
    let at = [0.0, 0.3];
    assert!(r.touches([0.0, 0.1, 0.0], [0.0, 0.1, 0.1], at, 1.0));
    assert!(!r.touches([0.0, -0.5, 0.0], [0.0, -0.5, 0.1], at, 1.0));
}

#[test]
fn a_goblin_gives_you_time_to_answer() {
    let r = rules();
    let raid = &r.goblin_raid;
    assert!(raid.tell_s >= r.guard.up_after_s, "a guard put up at the tell must be up in time");
    assert!(raid.wind_s[0] <= raid.wind_s[1] && raid.rest_s[0] <= raid.rest_s[1] && raid.crowd < raid.strike);
}
