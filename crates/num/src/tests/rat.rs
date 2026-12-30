use crate::{Fuel, Int, Rat};

fn rat(num: i64, den: i64) -> Rat {
    Rat::new(Int::from_i64(num), Int::from_i64(den), &mut Fuel::unlimited()).unwrap().unwrap()
}

#[test]
fn tenths_add_up() {
    let fuel = &mut Fuel::unlimited();
    assert_eq!(rat(1, 10).add(&rat(2, 10), fuel), Ok(rat(3, 10)));
    assert_eq!(rat(3, 10).sub(&rat(1, 10), fuel), Ok(rat(1, 5)));
}

#[test]
fn a_zero_denominator_is_no_fraction() {
    let fuel = &mut Fuel::unlimited();
    for num in [0, 1, -1, i64::MIN] {
        assert_eq!(Rat::new(Int::from_i64(num), Int::from_i64(0), fuel), Ok(None));
        assert_eq!(rat(num, 1).div(&rat(0, 5), fuel), Ok(None));
    }
    assert_eq!(rat(0, 5).pow(-1, fuel), Ok(None));
    assert_eq!(rat(0, 5).pow(i64::MIN, fuel), Ok(None));
}

#[test]
fn is_reduced_with_the_sign_on_top() {
    for (num, den) in [(6, -8), (-6, 8), (-3, 4)] {
        assert_eq!(rat(num, den).num(), &Int::from_i64(-3));
        assert_eq!(rat(num, den).den(), &Int::from_i64(4));
    }
    assert_eq!(rat(0, -7), rat(0, 1));
    assert_eq!(rat(i64::MIN, i64::MIN), rat(1, 1));
    assert_eq!(rat(1, i64::MIN).den().to_i64(), None);
    assert_eq!(rat(6, 3).to_int(), Some(&Int::from_i64(2)));
    assert_eq!(rat(5, 3).to_int(), None);
}

#[test]
fn multiplies_divides_and_raises() {
    let fuel = &mut Fuel::unlimited();
    assert_eq!(rat(2, 3).mul(&rat(-9, 4), fuel), Ok(rat(-3, 2)));
    assert_eq!(rat(2, 3).div(&rat(-4, 9), fuel), Ok(Some(rat(-3, 2))));
    assert_eq!(rat(-2, 3).pow(3, fuel), Ok(Some(rat(-8, 27))));
    assert_eq!(rat(-2, 3).pow(-3, fuel), Ok(Some(rat(-27, 8))));
    assert_eq!(rat(-2, 3).pow(0, fuel), Ok(Some(rat(1, 1))));
    assert_eq!(rat(0, 1).pow(0, fuel), Ok(Some(rat(1, 1))));
    assert_eq!(rat(-1, 1).pow(i64::MIN, fuel), Ok(Some(rat(1, 1))));
}

#[test]
fn floor_goes_down_on_both_sides_of_zero() {
    let fuel = &mut Fuel::unlimited();
    for (num, den, floor) in [(7, 2, 3), (-7, 2, -4), (6, 2, 3), (-6, 2, -3), (-1, 1000, -1), (0, 1, 0)] {
        assert_eq!(rat(num, den).floor(fuel), Ok(Int::from_i64(floor)));
    }
    assert_eq!(rat(-7, 2).neg(), rat(7, 2));
    assert_eq!(rat(-7, 2).abs(), rat(7, 2));
    assert_eq!(rat(-7, 2).signum(), -1);
}

#[test]
fn counts_the_decimals_when_they_end() {
    let fuel = &mut Fuel::unlimited();
    let cases =
        [(5, 1, Some(0)), (1, 2, Some(1)), (1, 5, Some(1)), (3, 8, Some(3)), (1, 80, Some(4)), (7, 25, Some(2))];
    for (num, den, places) in cases.into_iter().chain([(1, 3, None), (1, 6, None), (1, 7, None), (2, 15, None)]) {
        assert_eq!(rat(num, den).terminating(fuel), Ok(places), "{num}/{den}");
    }
}

#[test]
fn every_power_of_five_ends_and_its_neighbours_do_not() {
    let fuel = &mut Fuel::unlimited();
    let one = Int::from_i64(1);
    let mut power = one.clone();
    for places in 0..1500_u64 {
        let ends = |den: Int, fuel: &mut Fuel| Rat::new(one.clone(), den, fuel).unwrap().unwrap().terminating(fuel);
        assert_eq!(ends(power.clone(), fuel), Ok(Some(places)), "5^{places}");
        assert_eq!(ends(power.shl(places / 2, fuel).unwrap(), fuel), Ok(Some(places)), "5^{places} * 2^{}", places / 2);
        if places > 0 {
            // 5^n + 2 is odd and 2 over a multiple of five; 5^n * 3 has the right end but a wrong factor.
            assert_eq!(ends(power.add(&Int::from_i64(2)), fuel), Ok(None), "5^{places} + 2");
            assert_eq!(ends(power.mul(&Int::from_i64(3), fuel).unwrap(), fuel), Ok(None), "5^{places} * 3");
        }
        if places > 40 {
            let same_end = power.add(&Int::ONE.shl(70, fuel).unwrap());
            assert_eq!(ends(same_end, fuel), Ok(None), "5^{places} + 2^70");
        }
        power = power.mul(&Int::from_i64(5), fuel).unwrap();
    }
}
