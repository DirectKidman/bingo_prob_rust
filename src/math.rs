//! 順列・組み合わせ計算のユーティリティ。

use num_bigint::BigUint;
use num_traits::One;

/// u128 に収まらなかったときのメッセージ。
/// release ビルドでは桁あふれが黙って折り返すので、それで間違った値にならないよう
/// [`mul`] / [`add`] で桁あふれを検出してこれで panic する。
pub(crate) const OVERFLOW: &str =
    "count overflowed u128; use ColumnDpSolver for this card size and range";

/// 桁あふれしたら panic する掛け算。
pub(crate) fn mul(a: u128, b: u128) -> u128 {
    a.checked_mul(b).expect(OVERFLOW)
}

/// 桁あふれしたら panic する足し算。
pub(crate) fn add(a: u128, b: u128) -> u128 {
    a.checked_add(b).expect(OVERFLOW)
}

/// 順列 `P(n, r) = n! / (n - r)!` を計算する。
///
/// # Panics
/// `n < r` のとき、または結果が u128 に収まらないとき。
pub fn permutation(n: u128, r: u128) -> u128 {
    assert!(n >= r, "permutation: n ({}) must be >= r ({})", n, r);
    (0..r).fold(1, |acc, i| mul(acc, n - i))
}

/// 二項係数の行 `[C(n, 0), C(n, 1), ..., C(n, n)]`。
pub fn binomial_row(n: u128) -> Vec<BigUint> {
    let mut row = vec![BigUint::one()];
    for k in 1..=n {
        let next = &row[k as usize - 1] * (n - k + 1) / k;
        row.push(next);
    }
    row
}

/// `P(n, r)` (`n <= max_n`, `r <= max_r`) を事前計算したテーブル。
/// `n < r` のときは 0 を返す。値が u128 に収まらないときは `new` が panic する。
pub struct PermutationTable {
    table: Vec<Vec<u128>>,
}

impl PermutationTable {
    pub fn new(max_n: u128, max_r: u128) -> Self {
        let mut table = vec![vec![0u128; max_r as usize + 1]; max_n as usize + 1];
        for (n, row) in table.iter_mut().enumerate() {
            row[0] = 1;
            for r in 1..=(max_r as usize).min(n) {
                row[r] = mul((n - r + 1) as u128, row[r - 1]);
            }
        }
        PermutationTable { table }
    }

    pub fn get(&self, n: u128, r: u128) -> u128 {
        self.table[n as usize][r as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn permutation_values() {
        assert_eq!(permutation(15, 5), 360_360);
        assert_eq!(permutation(5, 0), 1);
        assert_eq!(permutation(5, 5), 120);
        assert_eq!(permutation(0, 0), 1);
    }

    #[test]
    #[should_panic]
    fn permutation_panics_when_r_exceeds_n() {
        permutation(3, 4);
    }

    #[test]
    #[should_panic(expected = "overflowed u128")]
    fn permutation_panics_on_overflow() {
        // 40! > u128::MAX
        permutation(40, 40);
    }

    #[test]
    #[should_panic(expected = "overflowed u128")]
    fn table_panics_on_overflow() {
        PermutationTable::new(40, 40);
    }

    #[test]
    fn binomial_row_values() {
        let row: Vec<u64> = binomial_row(5)
            .iter()
            .map(|x| x.try_into().unwrap())
            .collect();
        assert_eq!(row, vec![1, 5, 10, 10, 5, 1]);
        assert_eq!(binomial_row(75)[37].to_string(), "3446310324346630677300");
    }

    #[test]
    fn table_matches_permutation() {
        let table = PermutationTable::new(15, 5);
        for n in 0..=15 {
            for r in 0..=5 {
                let expected = if n >= r { permutation(n, r) } else { 0 };
                assert_eq!(table.get(n, r), expected, "P({}, {})", n, r);
            }
        }
    }
}
