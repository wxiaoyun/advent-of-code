pub fn part_one(input: impl AsRef<str>) -> i64 {
    let vector = parse_input(input);
    let n = vector.len();

    let mut n_intersect = 0;

    for i in 0..n {
        for j in i + 1..n {
            if intersets(&vector[i], &vector[j]) {
                println!("{i} {j} intersects");
                n_intersect += 1;
            } else {
                println!("{i} {j} DONT intersects");
            }
        }
    }

    n_intersect
}

pub fn part_two(input: impl AsRef<str>) -> i64 {
    let _ = parse_input(input);

    unimplemented!()
}

fn parse_input(input: impl AsRef<str>) -> Vec<[i64; 6]> {
    input
        .as_ref()
        .lines()
        .map(|l| {
            l.split([',', '@'])
                .map(|s| s.trim().parse::<i64>().unwrap())
                .collect::<Vec<_>>()
                .try_into()
                .unwrap()
        })
        .collect()
}

fn intersets(a: &[i64; 6], b: &[i64; 6]) -> bool {
    use num::Integer;
    // a = (x_0, y_0, z_0, v_0, u_0, w_0)
    // b = (x_1, y_1, z_1, v_1, u_1, w_1)
    // x_a = x_0 + v_0 * t
    // x_b = x_1 + v_1 * t
    // set x_a = x_b
    // x_0 + v_0 * t = x_1 + v_1 * t
    // t = (x_1 - x_0) / (v_0 - v_1)

    let [x_0, y_0, _, v_0, u_0, _] = a;
    let [x_1, y_1, _, v_1, u_1, _] = b;

    let (x_skip, t_x_intersect) = 'x: {
        let t_x_intersect_denom = x_1 - x_0;
        let t_x_intersect_num = v_0 - v_1;
        println!("{} {}", t_x_intersect_denom, t_x_intersect_num);
        if t_x_intersect_denom == 0 {
            break 'x (false, (0, 1));
        }

        if t_x_intersect_num == 0 {
            break 'x (true, (-1, -1));
        }

        if t_x_intersect_denom * t_x_intersect_num < 0 {
            return false;
        }

        let lcm = t_x_intersect_denom.abs().lcm(&t_x_intersect_num.abs());
        let t_x_intersect_denom = t_x_intersect_denom / lcm;
        let t_x_intersect_num = t_x_intersect_num / lcm;

        (false, (t_x_intersect_denom, t_x_intersect_num))
    };

    let (y_skip, t_y_intersect) = 'y: {
        let t_y_intersect_denom = y_1 - y_0;
        let t_y_intersect_num = u_0 - u_1;
        println!("{} {}", t_y_intersect_denom, t_y_intersect_num);
        if t_y_intersect_denom == 0 {
            break 'y (false, (0, 1));
        }

        if t_y_intersect_num == 0 {
            break 'y (true, (-1, -1));
        }

        if t_y_intersect_denom * t_y_intersect_num < 0 {
            return false;
        }

        let lcm = t_y_intersect_denom.abs().gcd(&t_y_intersect_num.abs());
        let t_y_intersect_denom = t_y_intersect_denom / lcm;
        let t_y_intersect_num = t_y_intersect_num / lcm;

        (false, (t_y_intersect_denom, t_y_intersect_num))
    };

    println!("{t_x_intersect:?}, {t_y_intersect:?}");

    if x_skip {
        return !y_skip;
    } else if y_skip {
        return false;
    } else {
        t_x_intersect == t_y_intersect
    }
}
