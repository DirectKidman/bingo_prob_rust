//! ビンゴラインの組み合わせに包除原理を適用するソルバー。
//!
//! - 初期化: `O(2^(2n+2) * n)` — ビンゴライン (2n+2 本) の部分集合を全列挙し、
//!   それらを全て揃えるのに各列で何マス必要かを求める。
//! - 1 手ごと: `O(4^n * n)` — 包除原理で「1 ライン以上揃っているカード」の枚数を数える。
//!
//! [`InclusionExclusionSolver::forecast`] で、ここから先の呼び出し順を全通り平均したときの
//! 各ターンまでのビンゴ確率も厳密に求められる。

use std::collections::HashMap;

use num_bigint::{BigInt, BigUint};
use num_rational::BigRational;
use num_traits::{One, ToPrimitive, Zero};

use super::to_percentages;
use crate::math::{binomial_row, mul, PermutationTable, OVERFLOW};

pub struct InclusionExclusionSolver {
    size: u128,
    range: u128,
    all_cards: u128,
    /// `required_cells[k]`: ちょうど `k` 本のラインの組それぞれについて、
    /// 全て揃えるのに各列で必要な (フリーマス以外の) マス数。
    required_cells: Vec<Vec<Vec<u128>>>,
    /// 各列で呼ばれた数字の個数。
    called_per_column: Vec<u128>,
    /// 各ターン終了時点でビンゴしているカードの枚数。
    bingo_cards: Vec<u128>,
    perm: PermutationTable,
}

impl InclusionExclusionSolver {
    /// # Panics
    /// `size` が偶数のとき、`range < size` のとき、またはカードの総数が u128 に収まらないとき
    /// (例えば 7x7 で `range >= 10`。そのサイズは [`ColumnDpSolver`](super::ColumnDpSolver) を使うこと)。
    /// カード総数が u128 に収まれば、`play` の途中の計算が u128 を超えても正確に数えられる。
    pub fn new(size: u128, range: u128) -> Self {
        assert!(size % 2 == 1, "size must be odd (the center cell is free)");
        assert!(range >= size, "range must be >= size");

        let perm = PermutationTable::new(range, size);
        let all_cards = perm
            .get(range, size)
            .checked_pow(size as u32 - 1)
            .map(|x| mul(x, perm.get(range, size - 1)))
            .expect(OVERFLOW);

        let mut solver = InclusionExclusionSolver {
            size,
            range,
            all_cards,
            required_cells: vec![],
            called_per_column: vec![0; size as usize],
            bingo_cards: vec![],
            perm,
        };
        solver.required_cells = solver.enumerate_line_sets();
        solver
    }

    /// ライン集合は `2n+2` ビットで表す: 下位 n ビットが縦、次の n ビットが横、上位 2 ビットが斜め。
    fn enumerate_line_sets(&self) -> Vec<Vec<Vec<u128>>> {
        let n = self.size;
        let center = n / 2;
        let column_mask = (1u128 << n) - 1;
        let row_mask = column_mask << n;
        let center_bit = 1u128 << center;

        let mut required_cells = vec![vec![]; (2 * n + 3) as usize];
        for line_set in 1..(1u128 << (2 * n + 2)) {
            let columns = line_set & column_mask;
            let rows = (line_set & row_mask) >> n;
            let diagonals = line_set >> (2 * n);

            // 縦ライン: その列を丸ごと使う。
            let mut cells: Vec<u128> = (0..n)
                .map(|c| match (columns >> c) & 1 {
                    1 if c == center => n - 1,
                    1 => n,
                    _ => 0,
                })
                .collect();

            // 横ライン: 縦ラインで数えていない列に 1 マスずつ。
            for r in (0..n).filter(|r| (rows >> r) & 1 == 1) {
                for c in (0..n).filter(|c| (columns >> c) & 1 == 0) {
                    if !(r == center && c == center) {
                        cells[c as usize] += 1;
                    }
                }
            }

            // 斜めライン: 縦・横ラインで数えていないマスに 1 マスずつ。
            // 列 c の対角マスは、主対角線なら行 c、反対角線なら行 n-1-c。
            let rows_reversed = rows.reverse_bits() >> (128 - n);
            for (d, covered_rows) in [(0, rows), (1, rows_reversed)] {
                if (diagonals >> d) & 1 == 1 {
                    let covered = columns | covered_rows | center_bit;
                    for c in (0..n).filter(|c| (covered >> c) & 1 == 0) {
                        cells[c as usize] += 1;
                    }
                }
            }

            required_cells[line_set.count_ones() as usize].push(cells);
        }
        required_cells
    }

    /// 包除原理で、現在ビンゴしているカードの枚数を数える。
    fn count_bingo_cards(&self) -> u128 {
        let n = self.size;
        let center = n / 2;
        // 各項 (ライン集合 L を全て揃えたカードの枚数) はカード総数以下なので u128 に収まるが、
        // 足し引きの途中の値は u128 を超えうる。そこで 2^128 を法として足し引きする。
        // 答えは 0 以上カード総数以下で u128 に収まるので、法の下で計算しても正確に求まる。
        let mut bingo_cards = 0u128;

        for (lines, line_sets) in self.required_cells.iter().enumerate() {
            for cells in line_sets {
                let mut ways = 1u128;
                for c in 0..n {
                    let called = self.called_per_column[c as usize];
                    let needed = cells[c as usize];
                    if needed > called {
                        ways = 0;
                        break;
                    }
                    let column_cells = if c == center { n - 1 } else { n };
                    ways = mul(
                        ways,
                        mul(
                            self.perm.get(called, needed),
                            self.perm.get(self.range - needed, column_cells - needed),
                        ),
                    );
                }
                if lines % 2 == 1 {
                    bingo_cards = bingo_cards.wrapping_add(ways);
                } else {
                    bingo_cards = bingo_cards.wrapping_sub(ways);
                }
            }
        }

        assert!(
            bingo_cards <= self.all_cards,
            "inclusion-exclusion produced an impossible count"
        );
        bingo_cards
    }

    /// 数字 `number` (`1..=size*range`) を呼び、その時点でビンゴしているカードの枚数を返す。
    ///
    /// # Panics
    /// `number` が範囲外のとき。
    pub fn play(&mut self, number: u128) -> u128 {
        assert!(
            (1..=self.size * self.range).contains(&number),
            "number {} is out of range",
            number
        );
        self.called_per_column[((number - 1) / self.range) as usize] += 1;

        let bingo = self.count_bingo_cards();
        self.bingo_cards.push(bingo);
        bingo
    }

    /// ここから先の呼び出し順を全通り平均したときの、各ターン終了時点までにビンゴしている確率 (厳密値, 0〜1)。
    ///
    /// 戻り値の `i` 番目はターン `m + i` (`m` はこれまでに呼んだ個数) の値で、
    /// `i = 0` は現在の確率、最後の要素は全ての数字を呼び終えた時点 (= 1)。
    /// 何も呼んでいない状態で使えば、ゲーム全体での「n 回目までにビンゴする確率」になる。
    /// 「ちょうど n 回目に初めてビンゴする確率」は隣り合う要素の差で求まる。
    ///
    /// ## 考え方
    /// 残り `R` 個からさらに `j` 個呼んだ時点で呼ばれている数字の集合は、
    /// 残りの `j` 個部分集合のどれもが等確率。列 `c` に新しく `b_c` 個入る場合の数は `Π C(残り_c, b_c)`。
    /// これを包除原理の式 `Σ_L ± Π_c P(呼ばれた数_c, 必要数_c) P(range - 必要数_c, マス数_c - 必要数_c)`
    /// に掛けて足すと、ライン集合 `L` ごとに列ごとの多項式の積になるので、
    /// その `x^j` の係数を `C(R, j) * カード総数` で割れば確率になる。
    pub fn forecast_exact(&self) -> Vec<BigRational> {
        let n = self.size;
        let center = n / 2;
        let column_cells = |c: u128| if c == center { n - 1 } else { n };
        let remaining: Vec<u128> = self
            .called_per_column
            .iter()
            .map(|a| self.range - a)
            .collect();
        let total_remaining: u128 = remaining.iter().sum();

        // polys[c][r]: 列 c でライン集合が r マス必要なときの、新しく呼ぶ個数 b についての多項式
        //   Σ_b C(残り_c, b) P(呼ばれた数_c + b, r) P(range - r, マス数_c - r) x^b
        let polys: Vec<Vec<Vec<BigUint>>> = (0..n)
            .map(|c| {
                let called = self.called_per_column[c as usize];
                let binom = binomial_row(remaining[c as usize]);
                (0..=column_cells(c))
                    .map(|r| {
                        let free =
                            BigUint::from(self.perm.get(self.range - r, column_cells(c) - r));
                        binom
                            .iter()
                            .enumerate()
                            .map(|(b, w)| w * &free * self.perm.get(called + b as u128, r))
                            .collect()
                    })
                    .collect()
            })
            .collect();

        // 必要マス数が同じライン集合はまとめて、包除原理の符号付きの個数にする。
        let mut groups: HashMap<&[u128], i64> = HashMap::new();
        for (lines, line_sets) in self.required_cells.iter().enumerate() {
            let sign = if lines % 2 == 1 { 1 } else { -1 };
            for cells in line_sets {
                *groups.entry(cells.as_slice()).or_default() += sign;
            }
        }

        let mut numerators = vec![BigInt::zero(); total_remaining as usize + 1];
        for (cells, multiplicity) in groups {
            if multiplicity == 0 {
                continue;
            }
            let product = (0..n).fold(vec![BigUint::one()], |acc, c| {
                convolve(&acc, &polys[c as usize][cells[c as usize] as usize])
            });
            for (j, coef) in product.into_iter().enumerate() {
                numerators[j] += BigInt::from(multiplicity) * BigInt::from(coef);
            }
        }

        let all_cards = BigInt::from(self.all_cards);
        binomial_row(total_remaining)
            .into_iter()
            .zip(numerators)
            .map(|(orders, numerator)| {
                assert!(
                    numerator >= BigInt::zero(),
                    "inclusion-exclusion produced a negative count"
                );
                BigRational::new(numerator, BigInt::from(orders) * &all_cards)
            })
            .collect()
    }

    /// [`forecast_exact`](Self::forecast_exact) を確率 (%) にしたもの。
    pub fn forecast(&self) -> Vec<f64> {
        self.forecast_exact()
            .iter()
            .map(|p| p.to_f64().unwrap() * 100.0)
            .collect()
    }

    /// カードの総数。
    pub fn all_cards(&self) -> u128 {
        self.all_cards
    }

    /// 各ターン終了時点でビンゴしているカードの枚数。
    pub fn bingo_cards(&self) -> &[u128] {
        &self.bingo_cards
    }

    /// 各ターン終了時点でビンゴしている確率 (%)。
    pub fn probabilities(&self) -> Vec<f64> {
        to_percentages(&self.bingo_cards, self.all_cards)
    }
}

fn convolve(a: &[BigUint], b: &[BigUint]) -> Vec<BigUint> {
    let mut out = vec![BigUint::zero(); a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        if x.is_zero() {
            continue;
        }
        for (j, y) in b.iter().enumerate() {
            out[i + j] += x * y;
        }
    }
    out
}
