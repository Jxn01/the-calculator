//! Factorials that are too long to be multiplied out before all their digits are needed.
use super::value::{exp, is_zero, ln, n, pi, pow, root, same, sq, sqrt};
use crate::{Fuel, Int, Known, Real, Value};
use alloc::rc::Rc;
use core::cmp::Ordering;

/// This many binary digits come from the logarithm, and more from the product.
const BORDER: i64 = 1 << 12;

fn f(n: i64) -> Value {
    Value::long_factorial(&Int::from_i64(n), &mut Fuel::unlimited()).unwrap()
}

fn sign(x: Value) -> Known<Ordering> {
    x.sign(&mut Fuel::unlimited()).unwrap()
}

/// The form of a factorial takes its digits from the number itself, so nothing but this test sees whether they are right.
#[test]
fn the_digits_are_those_of_the_product() {
    let fuel = &mut Fuel::unlimited();
    for k in [65_537, 70_001, 205_023] {
        let product = Int::factorial(k as u64, fuel).unwrap();
        let length = product.bits() as i64;
        let both_ways = [1, 60, BORDER - 100, length + 70, 200, BORDER + 100, BORDER - 1, BORDER, BORDER + 1, length];
        let kept = Real::factorial(Rc::new(Int::from_i64(k)));
        for known in both_ways {
            for x in [&kept, &Real::factorial(Rc::new(Int::from_i64(k)))] {
                let bits = known - length;
                let found = x.approx(bits, fuel).unwrap();
                let (found, right, unit) = if bits < 0 {
                    let unit = Int::ONE.shl(-bits as u64, fuel).unwrap();
                    (found.mul(&unit, fuel).unwrap(), product.clone(), unit)
                } else {
                    (found, product.shl(bits as u64, fuel).unwrap(), Int::ONE)
                };
                assert!(found.sub(&right).abs() <= unit, "{known} digits of {k}!");
            }
        }
    }
}

/// Twenty-one digits from mpmath, and the power of ten that brings them before the point.
#[test]
fn numbers_with_long_factorials_have_a_sign_and_digits() {
    let fuel = &mut Fuel::unlimited();
    for (name, x, digits, places) in [
        ("n!", f(65_600), "958059751288522061160", -287481),
        ("the next one", f(65_601), "628496777442783357342", -287486),
        ("a longer one", f(205_023), "250389893167686994690", -999984),
        ("beyond all products", f(387_420_489), "673526955805868154228", -3158983300),
        ("1 ÷ (n! + 1)", n(1) / (f(205_023) + n(1)), "399377142323510826596", 1000025),
        ("1 ÷ (1 − n!)", n(1) / (n(1) - f(205_023)), "-399377142323510826596", 1000025),
        ("1 ÷ (n! + π)", n(1) / (f(205_023) + pi()), "399377142323510826596", 1000025),
        ("1 − n! ÷ (n! + 1)", n(1) - f(205_023) / (f(205_023) + n(1)), "399377142323510826596", 1000025),
        ("n! ÷ (n! + 1) − 1", f(205_023) / (f(205_023) + n(1)) - n(1), "-399377142323510826596", 1000025),
        ("1 ÷ n! − 1 ÷ (n! + 1)", n(1) / f(205_023) - n(1) / (f(205_023) + n(1)), "159502101810493822768", 2000029),
        (
            "√2 ÷ (n! + 1) − √2 ÷ (n! + 2)",
            sq(2) / (f(205_023) + n(1)) - sq(2) / (f(205_023) + n(2)),
            "225570035607414562536",
            2000029,
        ),
        ("2 − √(4 − 1 ÷ n!)", n(2) - sqrt(n(4) - n(1) / f(65_600)), "260944058722608713712", 287523),
        (
            "1 − 1 ÷ (1 + 1 ÷ (n! + 1))",
            n(1) - n(1) / (n(1) + n(1) / (f(205_023) + n(1))),
            "399377142323510826596",
            1000025,
        ),
        (
            "1 − 1 ÷ (1 − 1 ÷ (n! + 1))",
            n(1) - n(1) / (n(1) - n(1) / (f(205_023) + n(1))),
            "-399377142323510826596",
            1000025,
        ),
        ("√(n! + 1) − √n!", sqrt(f(65_600) + n(1)) - sqrt(f(65_600)), "510826838295139612090", 143772),
        ("∛(1 ÷ (n! + 1))", root(3, n(1) / (f(205_023) + n(1))), "158657668649231350012", 333355),
        ("e^(−3000) + e^(−10^20)", exp(n(-3000)) + exp(n(0) - pow(n(10), n(20))), "130783901892125043787", 1323),
    ] {
        let found = (x * pow(n(10), n(places))).real.approx(40, fuel).unwrap();
        let right = Int::parse(digits, fuel).unwrap().unwrap().shl(40, fuel).unwrap();
        let more = found.abs().sub(&right.abs());
        assert_eq!(found.signum(), right.signum(), "{name}");
        assert!(more.signum() >= 0 && more < Int::ONE.shl(40, fuel).unwrap(), "{name}");
    }
}

#[test]
fn a_long_factorial_is_n_times_the_one_before() {
    for k in [65_537, 65_600, 205_023] {
        let difference = f(k) - n(k) * f(k - 1);
        assert_eq!(is_zero(&difference), Known::Yes(true), "{k}");
        for (change, right) in [(1, Ordering::Greater), (-1, Ordering::Less)] {
            assert_eq!(sign(difference.clone() + n(change)), Known::Yes(right), "{k}, {change}");
        }
    }
    same(f(65_600) * f(65_600) / f(65_600), f(65_600));
    same(sqrt(f(65_600)) * sqrt(f(65_600)), f(65_600));
    same(pow(root(3, f(65_600)), n(3)), f(65_600));
    // The last one that is a number in hand.
    assert!(f(65_536).as_rat().is_some() && f(65_537).as_rat().is_none());
}

/// It is above zero as every factorial, and nothing else is said of the difference to a number next to it.
#[test]
fn quotients_beside_a_round_number_are_on_the_right_side() {
    let (one, big) = (|| n(1), || f(205_023));
    for (name, x, right) in [
        ("n! ÷ (n! + 1) − 1", big() / (big() + one()) - one(), Ordering::Less),
        ("n! ÷ (n! − 1) − 1", big() / (big() - one()) - one(), Ordering::Greater),
        ("n! ÷ (1 − n!) + 1", big() / (one() - big()) + one(), Ordering::Less),
        ("−n! ÷ (n! + 1) + 1", (n(0) - big()) / (big() + one()) + one(), Ordering::Greater),
        ("(n! + 1) ÷ (2n! + 3) − 1 ÷ 2", (big() + one()) / (n(2) * big() + n(3)) - one() / n(2), Ordering::Less),
        ("(n! + 2) ÷ (2n! + 3) − 1 ÷ 2", (big() + n(2)) / (n(2) * big() + n(3)) - one() / n(2), Ordering::Greater),
        ("√2 (n! + 1) ÷ n! − √2", sq(2) * (big() + one()) / big() - sq(2), Ordering::Greater),
        ("1 ÷ (n! + 1) − 1 ÷ n!", one() / (big() + one()) - one() / big(), Ordering::Less),
        ("1 ÷ (1 − n!)³ + 1 ÷ n!³", one() / pow(one() - big(), n(3)) + one() / pow(big(), n(3)), Ordering::Less),
    ] {
        assert_eq!(sign(x), Known::Yes(right), "{name}");
    }
    assert_eq!(is_zero(&(big() / (big() + one()) + one() / (big() + one()) - one())), Known::Yes(true));
}

/// A number of which no digit can be had still adds up and goes away again.
#[test]
fn sums_do_without_digits() {
    let tower = || exp(pow(n(10), n(30)));
    same(tower() + pi() - tower(), pi());
    // Its sign is that of its form.
    same((tower() + tower()) / tower(), n(2));
    same(ln(tower()), pow(n(10), n(30)));
    assert_eq!(sign(n(1) - tower()), Known::Yes(Ordering::Less));
}
