use assert_eq_float::debug_assert_ne_float;

#[test]
fn basic() {
    debug_assert_ne_float!(0.0, 1e-7);
    debug_assert_ne_float!(0.0, 1e-7; "eq");
    debug_assert_ne_float!(0.0, 1e-7, 1e-7);
    debug_assert_ne_float!(0.0, 1e-7, 1e-7; "eq");
    debug_assert_ne_float!(f32::INFINITY, f32::NEG_INFINITY);
    debug_assert_ne_float!(f64::INFINITY, f64::NEG_INFINITY; "eq");
    debug_assert_ne_float!(0.0, f64::MIN_POSITIVE, f64::MIN_POSITIVE);
    debug_assert_ne_float!(0.0, f64::MIN_POSITIVE, f64::MIN_POSITIVE; "eq");
}

#[cfg(debug_assertions)]
#[test]
#[should_panic]
fn should_panic_not_release() {
    debug_assert_ne_float!(0.0, 0.0);
}

#[cfg(not(debug_assertions))]
#[test]
fn should_panic_not_release() {
    debug_assert_ne_float!(0.0, 0.0);
}
