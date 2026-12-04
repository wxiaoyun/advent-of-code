use std::{
    char,
    collections::{HashMap, HashSet},
};

use tap::Pipe;

const WAYPOINT_PAT: &str = "roygbv";

pub fn part_one(input: impl AsRef<str>) -> i64 {
    println!("{:?}", input.as_ref());
    let lkup = next_lookup(WAYPOINT_PAT);

    input
        .as_ref()
        .trim()
        .chars()
        .fold(0usize, |i, ch| {
            let steps = lkup
                .get(i.rem_euclid(WAYPOINT_PAT.len()))
                .and_then(|hm| hm.get(&ch))
                .copied()
                .unwrap();
            println!("{:?} {:?}", i, steps);
            (i + steps)
        })
        .pipe(|i| i as i64)
}

pub fn part_two(input: impl AsRef<str>) -> i64 {
    let lkup = next_lookup(WAYPOINT_PAT);

    let mut cnt: HashMap<char, usize> =
        input
            .as_ref()
            .trim()
            .chars()
            .fold(HashMap::new(), |mut hm, ch| {
                let e = hm.entry(ch).or_default();
                *e += 1;
                hm
            });

    let mut new_input = vec![];
    let mut cur_pos = 0;

    while !cnt.is_empty() {
        let mut to_remove = cnt.iter().nth(0).map(|(ch, cnt)| *ch).unwrap();
        let mut to_remove_dist = lkup[cur_pos].get(&to_remove).copied().unwrap();

        for (ch, _) in cnt.iter() {
            let dist = lkup[cur_pos].get(&ch).copied().unwrap();
            if dist > to_remove_dist {
                to_remove = *ch;
                to_remove_dist = dist;
            }
        }

        new_input.push(vec![to_remove; cnt.remove(&to_remove).unwrap()]);
        cur_pos = (cur_pos + to_remove_dist) % WAYPOINT_PAT.len();
    }

    new_input
        .iter()
        .map(|v| v.iter().collect::<String>())
        .collect::<String>()
        .pipe(|s| part_one(s))
}

fn next_lookup(pat: &str) -> Vec<HashMap<char, usize>> {
    let chr_set = pat.chars().collect::<HashSet<_>>();
    let mut next_dist = chr_set
        .iter()
        .copied()
        .map(|c| (c, usize::MAX))
        .collect::<HashMap<_, _>>();

    let pat2 = pat.chars().chain(pat.chars()).collect::<Vec<_>>();
    let mut ret = vec![Default::default(); pat.len()];
    for (i, ch) in pat2.iter().enumerate().rev() {
        ret[i % pat.len()] = next_dist.clone();

        next_dist.iter_mut().for_each(|(other, dist)| {
            if ch == other {
                *dist = 1;
            } else if *dist == usize::MAX {
                // still MAX
            } else {
                *dist += 1;
            }
        });

        println!("{:?} {:?}", i, next_dist);
    }

    println!("{:?}", ret);

    ret
}
