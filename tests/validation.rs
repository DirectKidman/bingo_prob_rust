//! 入力チェックと、u128 の桁あふれの扱いのテスト。

use bingo::{CellSearchSolver, ColumnDpSolver, InclusionExclusionSolver};
use num_bigint::BigUint;

// ---- 偶数サイズ ----

#[test]
#[should_panic(expected = "size must be odd")]
fn cell_search_rejects_even_size() {
    CellSearchSolver::new(4, 15);
}

#[test]
#[should_panic(expected = "size must be odd")]
fn inclusion_exclusion_rejects_even_size() {
    InclusionExclusionSolver::new(4, 15);
}

#[test]
#[should_panic(expected = "size must be odd")]
fn column_dp_rejects_even_size() {
    ColumnDpSolver::new(4, 15);
}

// ---- range < size ----

#[test]
#[should_panic(expected = "range must be >= size")]
fn cell_search_rejects_small_range() {
    CellSearchSolver::new(5, 4);
}

#[test]
#[should_panic(expected = "range must be >= size")]
fn inclusion_exclusion_rejects_small_range() {
    InclusionExclusionSolver::new(5, 4);
}

#[test]
#[should_panic(expected = "range must be >= size")]
fn column_dp_rejects_small_range() {
    ColumnDpSolver::new(5, 4);
}

#[test]
#[should_panic(expected = "size must be <= 16")]
fn column_dp_rejects_huge_size() {
    ColumnDpSolver::new(17, 51);
}

// ---- 範囲外の数字 (0 と size*range+1) ----

#[test]
#[should_panic(expected = "out of range")]
fn cell_search_rejects_zero() {
    CellSearchSolver::new(3, 3).play(0);
}

#[test]
#[should_panic(expected = "out of range")]
fn cell_search_rejects_too_large_number() {
    CellSearchSolver::new(3, 3).play(10);
}

#[test]
#[should_panic(expected = "out of range")]
fn inclusion_exclusion_rejects_zero() {
    InclusionExclusionSolver::new(5, 15).play(0);
}

#[test]
#[should_panic(expected = "out of range")]
fn inclusion_exclusion_rejects_too_large_number() {
    InclusionExclusionSolver::new(5, 15).play(76);
}

#[test]
#[should_panic(expected = "out of range")]
fn column_dp_rejects_zero() {
    ColumnDpSolver::new(5, 15).play(0);
}

#[test]
#[should_panic(expected = "out of range")]
fn column_dp_rejects_too_large_number() {
    ColumnDpSolver::new(5, 15).play(76);
}

// ---- u128 の桁あふれ ----

#[test]
#[should_panic(expected = "overflowed u128")]
fn inclusion_exclusion_panics_when_all_cards_overflow() {
    // 7x7, 各列 21 個: カード総数は約 3e60 で u128 に収まらない。
    InclusionExclusionSolver::new(7, 21);
}

#[test]
#[should_panic(expected = "overflowed u128")]
fn cell_search_panics_when_all_cards_overflow() {
    CellSearchSolver::new(7, 21);
}

/// カード総数がぎりぎり u128 に収まる設定では、途中の足し引きが u128 を超えても正確に数えられること。
/// (以前は 5x5・各列 42 個の 38 回目で、正しい値なのに「負の数になった」と誤って panic していた。)
#[test]
fn inclusion_exclusion_is_exact_near_u128_limit() {
    // 5x5 は range 42、7x7 は range 9 がカード総数の u128 上限。
    for (size, range) in [(5u128, 42u128), (7, 9)] {
        let mut dp = ColumnDpSolver::new(size, range);
        let mut ie = InclusionExclusionSolver::new(size, range);
        assert_eq!(*dp.all_cards(), BigUint::from(ie.all_cards()));
        for n in 1..=size * range {
            assert_eq!(
                BigUint::from(ie.play(n)),
                dp.play(n),
                "size={} range={} n={}",
                size,
                range,
                n
            );
        }
    }
}
