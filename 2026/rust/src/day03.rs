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
