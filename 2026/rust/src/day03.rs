pub fn part_one(input: impl AsRef<str>) -> i64 {
    let mat = input
        .as_ref()
        .lines()
        .map(|l| l.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let mut n_sq = 0;
    let (_, ncol) = (mat.len(), mat[0].len());

    for (i, row) in mat.iter().enumerate() {
        for (j, c) in row.iter().copied().enumerate() {
            if c != '#' {
                continue;
            }

            'next: for r in j + 1..ncol {
                if row.get(r).copied() != Some('#') {
                    continue;
                }

                let l = r - j;
                for (ii, jj) in [(i + l, j), (i + l, j + l)] {
                    if mat.get(ii).and_then(|row| row.get(jj)).copied() != Some('#') {
                        continue 'next;
                    }
                }

                n_sq += 1;
            }
        }
    }

    n_sq
}

pub fn part_two(input: impl AsRef<str>) -> i64 {
    let mat = input
        .as_ref()
        .lines()
        .map(|l| l.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let (nrow, ncol) = (mat.len(), mat[0].len());

    let mut n_sq = 0;
    let (mut dy, mut dx) = (0i64, 0i64);
    loop {
        dx += 1;
        if dx as usize == ncol {
            dy -= 1;
            dx = 1;
        }
        assert!((dx as usize) < ncol);
        if (dy.abs() as usize) == nrow {
            break;
        }

        for (i, row) in mat.iter().enumerate() {
            'next: for (j, c) in row.iter().copied().enumerate() {
                if c != '#' {
                    continue;
                }

                let i = i as i64;
                let j = j as i64;

                // for (ii, jj) in [
                for (ii, jj) in [
                    (i + dy, j + dx),
                    // , (i + l, j + l)] {
                    (i + dx + dy, j + dx - dy),
                    // (i + l, j)
                    (i + dx, j - dy),
                ] {
                    if ii.min(jj) < 0 || ii >= nrow as i64 || jj >= ncol as i64 {
                        break 'next;
                    }

                    // println!("{ii}, {jj}");

                    let ii = ii as usize;
                    let jj = jj as usize;

                    if mat.get(ii).and_then(|row| row.get(jj)).copied() != Some('#') {
                        continue 'next;
                    }
                }

                n_sq += 1;
                // println!("Square found: {i}, {j}\ndx: {dx}, dy: {dy}");
            }
        }
    }

    n_sq
}
