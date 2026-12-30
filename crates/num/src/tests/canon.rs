//! Forms that must come out alike, and how they are written.
use crate::{Canon, Fuel, Int, Rat, Stop};
use alloc::string::{String, ToString};
use alloc::vec::Vec;

fn f(top: i64, bottom: i64) -> Canon {
    Canon::fraction(top, bottom, &mut Fuel::unlimited()).unwrap()
}

fn n(value: i64) -> Canon {
    f(value, 1)
}

/// The operations without a budget, and as operators.
#[derive(Clone, Debug, PartialEq)]
struct Form(Canon);

macro_rules! operators {
    ($($name:ident $method:ident $of:ident),*) => {$(
        impl core::ops::$name for Form {
            type Output = Form;
            fn $method(self, other: Form) -> Form {
                Form(self.0.$of(&other.0, &mut Fuel::unlimited()).unwrap())
            }
        }
    )*};
}
operators!(Add add add, Sub sub sub, Mul mul mul);

impl core::ops::Div for Form {
    type Output = Form;
    fn div(self, other: Form) -> Form {
        let inverse = other.0.inverse(&mut Fuel::unlimited()).unwrap();
        Form(self.0.mul(&inverse, &mut Fuel::unlimited()).unwrap())
    }
}

fn w(value: i64) -> Form {
    Form(n(value))
}

fn q(top: i64, bottom: i64) -> Form {
    Form(f(top, bottom))
}

fn pi() -> Form {
    Form(Canon::pi())
}

impl Form {
    fn pow(self, top: i64, bottom: i64) -> Form {
        let exponent = f(top, bottom).as_rat().unwrap().clone();
        Form(self.0.power_of_positive(&exponent, &mut Fuel::unlimited()).unwrap())
    }

    fn sqrt(self) -> Form {
        self.pow(1, 2)
    }

    fn ln(self) -> Form {
        Form(self.0.ln(&mut Fuel::unlimited()).unwrap())
    }

    fn exp(self) -> Form {
        Form(self.0.exp(&mut Fuel::unlimited()).unwrap())
    }

    fn cos(self) -> Form {
        Form(self.0.direction(&mut Fuel::unlimited()).unwrap().cos)
    }

    fn sin(self) -> Form {
        Form(self.0.direction(&mut Fuel::unlimited()).unwrap().sin)
    }

    fn atan(self) -> Form {
        Form(self.0.atan(&mut Fuel::unlimited()).unwrap())
    }

    fn asin(self) -> Form {
        Form(self.0.asin(&mut Fuel::unlimited()).unwrap())
    }

    fn cleared(self) -> Form {
        Form(self.0.cleared(&mut Fuel::unlimited()).unwrap())
    }

    fn text(self) -> String {
        self.0.exact().map_or("none".into(), |form| form.to_string())
    }
}

fn root(value: i64) -> Form {
    w(value).sqrt()
}

#[test]
fn roots_multiply_and_cancel() {
    assert_eq!((root(2) + w(1)) * (root(2) - w(1)), w(1));
    assert_eq!(root(2) * root(3), root(6));
    assert_eq!(root(8), w(2) * root(2));
    assert_eq!(root(12) + root(27), w(5) * root(3));
    assert_eq!(q(1, 2).sqrt(), root(2) / w(2));
    assert_eq!(q(9, 4).sqrt(), q(3, 2));
    assert_eq!(w(8).pow(-2, 3), q(1, 4));
    assert_eq!(w(2).pow(1, 3) * w(2).pow(1, 6), root(2));
    assert_eq!((root(2) + root(3)) * (root(2) + root(3)), w(5) + w(2) * root(6));
    assert_eq!((pi() * root(3)).pow(3, 2) * (pi() * root(3)).sqrt(), w(3) * pi() * pi());
}

#[test]
fn a_root_of_a_sum_opens_where_it_can() {
    assert_eq!((w(3) + w(2) * root(2)).sqrt(), w(1) + root(2));
    assert_eq!((w(3) - w(2) * root(2)).sqrt(), root(2) - w(1));
    assert_eq!((w(5) + w(2) * root(6)).sqrt(), root(2) + root(3));
    assert_eq!((w(5) - w(2) * root(6)).sqrt(), root(3) - root(2));
    assert_eq!((w(17) + w(12) * root(2)).pow(1, 4), w(1) + root(2));
    assert_eq!((w(2) + root(3)).sqrt(), (root(6) + root(2)) / w(2));
    // What does not open keeps together and comes back when it is squared.
    let nested = (w(1) + root(2)).sqrt();
    assert_eq!(nested.clone() * nested, w(1) + root(2));
    let nested = (w(1) + pi()).sqrt();
    assert_eq!(nested.clone() * nested.clone() * nested.clone() / nested, w(1) + pi());
}

#[test]
fn denominators_go_where_they_can() {
    assert_eq!(w(1) / (w(1) + root(2)), root(2) - w(1));
    assert_eq!(w(1) / (root(5) - root(3)), (root(5) + root(3)) / w(2));
    let root_of_square = (w(1) + pi() * pi()).sqrt();
    assert_eq!(w(1) / (pi() + root_of_square.clone()), root_of_square - pi());
    assert_eq!(w(1) / (w(1) + pi()) + pi() / (w(1) + pi()), w(1));
    let sum = w(1) + root(2) + root(3);
    assert_eq!(sum.clone() / sum.clone(), w(1));
    assert_eq!((w(3) * sum.clone()) / (w(-2) * sum), q(-3, 2));
    let (a, b) = (pi() + w(1), pi() + root(2) + w(3));
    let left = w(1) / a.clone() + w(1) / b.clone();
    let right = (a.clone() + b.clone()) / (a * b);
    assert_ne!(left, right);
    assert_eq!((left - right).cleared(), w(0));
}

#[test]
fn sines_and_cosines_become_sums() {
    let (sin, cos) = (w(1).sin(), w(1).cos());
    assert_eq!(sin.clone() * sin.clone() + cos.clone() * cos.clone(), w(1));
    assert_eq!(w(2).cos(), w(1) - w(2) * sin.clone() * sin.clone());
    assert_eq!(
        w(2).sin() / sin.clone() - w(2) * cos.clone(),
        w(0) * pi() + w(2).sin() / sin.clone() - w(2) * cos.clone()
    );
    assert_eq!((w(2).sin() / sin.clone() - w(2) * cos.clone()).cleared(), w(0));
    assert_eq!(w(-1).cos(), cos);
    assert_eq!(w(-1).sin(), w(-1) * sin.clone());
    assert_eq!((w(1) + pi() / w(2)).sin(), cos);
    assert_eq!((w(1) + pi() / w(4)).sin(), (sin.clone() + cos.clone()) * root(2) / w(2));
    let tan = sin.clone() / cos.clone();
    assert_eq!(tan.clone() * cos.clone(), sin);
    assert_eq!((w(1) + tan.clone() * tan - w(1) / (cos.clone() * cos)).cleared(), w(0));
}

#[test]
fn known_angles_have_known_values() {
    let turn = |top, bottom| pi() * q(top, bottom);
    assert_eq!(turn(1, 6).sin(), q(1, 2));
    assert_eq!(turn(1, 4).cos(), root(2) / w(2));
    assert_eq!(turn(1, 5).cos(), (w(1) + root(5)) / w(4));
    assert_eq!(turn(1, 12).sin(), (root(6) - root(2)) / w(4));
    for (top, bottom) in [(1, 7), (3, 8), (5, 12), (9, 10), (7, 5), (2, 3), (13, 15)] {
        let (sin, cos) = (turn(top, bottom).sin(), turn(top, bottom).cos());
        assert_eq!(sin.clone() * sin + cos.clone() * cos.clone(), w(1), "{top}/{bottom}");
        assert_eq!(turn(-top, bottom).cos(), cos, "{top}/{bottom}");
        assert_eq!(turn(top + 2 * bottom, bottom).cos(), cos, "{top}/{bottom}");
        assert_eq!(turn(top + bottom, bottom).cos(), w(-1) * cos, "{top}/{bottom}");
    }
    assert_eq!(turn(1, 8).sin() * turn(1, 8).cos(), root(2) / w(4));
}

#[test]
fn logarithms_and_powers_of_e_undo_each_other() {
    assert_eq!(w(8).ln() / w(2).ln(), w(3));
    assert_eq!(w(5).ln().exp(), w(5));
    assert_eq!(w(5).exp().ln(), w(5));
    assert_eq!((w(3).ln() / w(2)).exp(), root(3));
    assert_eq!(q(3, 2).ln(), w(3).ln() - w(2).ln());
    assert_eq!((pi() * root(2)).ln(), pi().ln() + w(2).ln() / w(2));
    assert_eq!((pi() + w(1)).ln().exp(), pi() + w(1));
    assert_eq!(w(1).exp() * w(-1).exp(), w(1));
    assert_eq!((w(2) + pi() * w(2)).ln() - w(2).ln(), (w(1) + pi()).ln());
    // (2^√2)^√2 = 4
    let power = (root(2) * w(2).ln()).exp();
    assert_eq!((root(2) * power.ln()).exp(), w(4));
    let (more, less) = (w(3).exp(), w(-3).exp());
    let (cosh, sinh) = ((more.clone() + less.clone()) / w(2), (more - less) / w(2));
    assert_eq!(cosh.clone() * cosh - sinh.clone() * sinh, w(1));
}

#[test]
fn the_direction_of_an_arc_is_known() {
    assert_eq!(q(3, 4).atan().sin(), q(3, 5));
    assert_eq!((w(2) * q(1, 2).atan()).sin(), q(4, 5));
    assert_eq!((q(1, 3).atan() - w(1)).cos() * root(10), w(3) * w(1).cos() + w(1).sin());
    assert_eq!((w(1) / pi()).asin().sin(), w(1) / pi());
    assert_eq!(q(-1, 2).atan(), w(-1) * q(1, 2).atan());
    assert_eq!(pi().atan().sin() / pi().atan().cos(), pi());
}

#[test]
fn a_root_of_a_square_keeps_its_sign_open() {
    // Only the square of cos 4, which is below zero, is known to be above zero.
    let cos = w(4).cos();
    assert_ne!((cos.clone() * cos.clone()).sqrt(), cos);
    // So it is with sums: 3 − π is below zero and 4 − π above it, which a form does not know.
    for sum in [w(3) - pi(), w(4) - pi()] {
        let square = sum.clone() * sum.clone();
        for root in [sum.clone(), w(0) - sum.clone()] {
            assert_ne!(square.clone().sqrt(), root);
            assert_ne!(square.clone().ln(), w(2) * root.ln());
        }
        assert_eq!((square * sum.clone()).ln(), w(3) * sum.ln());
    }
    // −cos 4 is above zero, so its root is one.
    let minus = w(-1) * cos;
    assert_eq!(minus.clone().sqrt() * minus.clone().sqrt(), minus);
    assert_eq!(minus.clone().ln().exp(), minus);
    assert_eq!((w(4) * minus.clone()).ln() - w(4).ln(), minus.ln());
}

#[test]
fn long_forms_keep_together() {
    let sum = w(1) + pi();
    let power = |form: &Form, n| Form(form.0.power(n, &mut Fuel::unlimited()).unwrap());
    assert_eq!(power(&sum, 100) / power(&sum, 99), sum);
    assert_eq!(power(&(w(1) + root(2)), 100) * power(&(root(2) - w(1)), 100), w(1));
    assert_eq!(power(&sum, 3), w(1) + w(3) * pi() + w(3) * pi() * pi() + pi() * pi() * pi());
    // 25 · 25 products of roots that have nothing in common
    let primes = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83, 89, 97];
    let roots = primes.iter().fold(w(0), |sum, &p| sum + root(p));
    let cubes = primes.iter().fold(w(0), |sum, &p| sum + w(p).pow(1, 3));
    let product = roots.clone() * cubes.clone();
    assert_eq!(product.clone() / cubes, roots);
    assert_eq!(product.clone() / product, w(1));
}

#[test]
fn a_fraction_is_not_taken_for_anything_else() {
    assert!(!q(1, 3).0.is_surely_irrational() && !w(0).0.is_surely_irrational());
    assert!((root(2) + q(1, 3)).0.is_surely_irrational());
}

#[test]
fn an_unknown_number_equals_only_itself() {
    let (a, b) = (Form(Canon::opaque(None)), Form(Canon::opaque(None)));
    assert_eq!(a.clone() - a.clone(), w(0));
    assert_ne!(a.clone() - b.clone(), w(0));
    assert_ne!(a, b);
}

#[test]
fn powers_too_large_to_write_out_are_powers_of_e() {
    let large = |n| Form(n_to(9, n));
    assert_eq!(large(387_420_489) / large(387_420_488), w(9));
    assert_eq!(large(1 << 40).ln(), q(1 << 41, 1) * w(3).ln());
    assert_eq!(Form(n_to(-9, (1 << 40) + 1)), w(-1) * large((1 << 40) + 1));
}

fn n_to(base: i64, exponent: i64) -> Canon {
    n(base).power(exponent, &mut Fuel::unlimited()).unwrap()
}

#[test]
fn is_written_the_way_people_write() {
    let cases = [
        (w(1) + root(2), "1 + √2"),
        (root(2) / w(2), "√2 ÷ 2"),
        (pi() / w(4), "π ÷ 4"),
        (q(1, 3), "1/3"),
        (q(-1, 3), "−1/3"),
        (w(-7), "−7"),
        (w(0), "0"),
        (w(9).ln(), "2 ln(3)"),
        (root(2) - w(1), "√2 − 1"),
        (w(-1) - root(2), "−1 − √2"),
        ((w(1) + root(5)) / w(2), "(1 + √5) ÷ 2"),
        ((root(6) - root(2)) / w(4), "(√6 − √2) ÷ 4"),
        (root(3) + root(6) + root(5) + w(2).pow(1, 3), "√3 + √5 + √6 + ∛2"),
        (w(2) * pi() * root(3) / w(5), "2 √3 π ÷ 5"),
        (w(1) / pi(), "1 ÷ π"),
        (root(2) / (w(2) * pi()), "√2 ÷ (2 π)"),
        (w(1) + pi() + pi() * pi(), "1 + π + π^2"),
        (w(1).exp(), "e"),
        (w(-1).exp(), "1 ÷ e"),
        (w(2).exp() - w(1), "e^2 − 1"),
        (root(2).exp(), "e^(√2)"),
        ((w(1).exp() - w(-1).exp()) / w(2), "(e − e^(−1)) ÷ 2"),
        (w(1).sin(), "sin(1)"),
        (w(1).sin() / w(1).cos(), "sin(1) ÷ cos(1)"),
        ((pi() / w(3)).cos() + root(2).cos(), "(1 + 2 cos(√2)) ÷ 2"),
        ((pi() / w(7)).sin(), "sin(π ÷ 7)"),
        ((pi() / w(7)).cos(), "cos(π ÷ 7)"),
        ((pi() / w(8)).cos(), "√(2 + √2) ÷ 2"),
        ((pi() / w(10)).sin(), "(√5 − 1) ÷ 4"),
        (pi().sqrt(), "√π"),
        (w(32).pow(2, 25), "4^(1 ÷ 5)"),
        (w(1) + root(2) + root(3) + root(5) + root(7), "none"),
        (w(2).atan(), "none"),
        ((w(1) + root(2)).sqrt(), "none"),
        (w(1) / (w(1) + pi()), "none"),
        (Form(Canon::opaque(None)), "none"),
        (Form(n_to(3, 5000)), "none"),
    ];
    for (form, text) in cases {
        assert_eq!(form.clone().text(), text, "{form:?}");
    }
}

#[test]
fn factors_found_and_factors_left_alone() {
    let fuel = &mut Fuel::unlimited();
    let factors = |n: &Int, fuel: &mut Fuel| crate::factor::factor(&n.magnitude(), fuel).unwrap();
    let small = |list: &[(i64, u64)]| {
        list.iter().map(|&(base, times)| (Int::from_i64(base), times)).collect::<alloc::vec::Vec<_>>()
    };
    assert_eq!(factors(&Int::ZERO, fuel), small(&[(0, 1)]));
    assert_eq!(factors(&Int::ONE, fuel), []);
    assert_eq!(factors(&Int::from_i64(360), fuel), small(&[(2, 3), (3, 2), (5, 1)]));
    assert_eq!(factors(&Int::from_i64(8191 * 8191 * 7), fuel), small(&[(7, 1), (8191, 2)]));
    assert_eq!(factors(&Int::from_i64(10_007 * 10_007), fuel), small(&[(10_007, 2)]));
    assert_eq!(factors(&Int::from_i64(1_000_000_007), fuel), small(&[(1_000_000_007, 1)]));
    // Two large primes stay together, and nobody says that this is a prime.
    let both = Int::from_i64(10_007 * 10_009);
    assert_eq!(factors(&both, fuel), [(both.clone(), 1)]);
    assert!(!crate::factor::is_surely_prime(&both));
    let long = Int::from_i64(15).pow(6006, fuel).unwrap();
    assert_eq!(factors(&long, fuel), small(&[(3, 6006), (5, 6006)]));
    // A long number loses its first few primes, however often they are in it.
    let long = Int::from_i64(10).pow(4099, fuel).unwrap().mul(&Int::from_i64(47 * 53), fuel).unwrap();
    assert_eq!(factors(&long, fuel), small(&[(2, 4099), (5, 4099), (47, 1), (53, 1)]));
    for times in [1, 2, 3, 4, 7, 8, 11, 1000, 1023, 1024, 1025] {
        let long = Int::from_i64(3).pow(times, fuel).unwrap().mul(&long, fuel).unwrap();
        assert_eq!(factors(&long, fuel)[1], (Int::from_i64(3), times));
    }
    // And a long power has a short base, whose factors count as often as the power says.
    let power = |base: i64, fuel: &mut Fuel| Int::from_i64(base).pow(1000, fuel).unwrap();
    let long = power(53 * 101, fuel).mul(&Int::from_i64(7), fuel).unwrap();
    assert_eq!(factors(&long, fuel), small(&[(7, 1), (53, 1000), (101, 1000)]));
    let long = power(10_007, fuel).mul(&Int::from_i64(49), fuel).unwrap();
    assert_eq!(factors(&long, fuel), small(&[(7, 2), (10_007, 1000)]));
    let factorial = Int::factorial(300, fuel).unwrap();
    let product = factors(&factorial, fuel).iter().fold(Rat::from(Int::ONE), |product, (base, times)| {
        let power = base.pow(*times, &mut Fuel::unlimited()).unwrap();
        product.mul(&power.into(), &mut Fuel::unlimited()).unwrap()
    });
    assert_eq!(product, factorial.into());
}

/// Also where there is nothing to do: a loop of such calls must come to an end.
#[test]
fn every_question_about_a_form_costs_something() {
    let two_thirds = Rat::new(Int::from_i64(2), Int::from_i64(3), &mut Fuel::unlimited()).unwrap().unwrap();
    let one = Rat::from(Int::ONE);
    for x in [n(0), n(7), pi().0, w(1).cos().0, (pi() + w(1)).0] {
        type Question<'a> = &'a dyn Fn(&Canon, &mut Fuel) -> Result<(), Stop>;
        let questions: [(&str, Question); 12] = [
            ("power(0)", &|x, fuel| x.power(0, fuel).map(drop)),
            ("power(1)", &|x, fuel| x.power(1, fuel).map(drop)),
            ("power_of_positive(1)", &|x, fuel| x.power_of_positive(&one, fuel).map(drop)),
            ("power_of_positive(2/3)", &|x, fuel| x.power_of_positive(&two_thirds, fuel).map(drop)),
            ("root_of_square", &|x, fuel| x.root_of_square(fuel).map(drop)),
            ("angle_with_sine", &|x, fuel| x.angle_with_sine(fuel).map(drop)),
            ("angle_with_tangent", &|x, fuel| x.angle_with_tangent(fuel).map(drop)),
            ("as_piece", &|x, fuel| x.as_piece(fuel).map(drop)),
            ("quotient", &|x, fuel| x.quotient(x, fuel).map(drop)),
            ("cleared", &|x, fuel| x.cleared(fuel).map(drop)),
            ("separation", &|x, fuel| x.separation(fuel).map(drop)),
            ("scale", &|x, fuel| x.scale(&two_thirds, fuel).map(drop)),
        ];
        let free = questions.iter().filter(|(_, ask)| ask(&x, &mut Fuel::new(0)) != Err(Stop::Budget));
        let free: Vec<&str> = free.map(|(name, _)| *name).collect();
        assert!(free.is_empty(), "{x:?}: {free:?}");
    }
}
