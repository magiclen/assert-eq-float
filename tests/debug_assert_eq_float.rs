use assert_eq_float::debug_assert_eq_float;

#[test]
fn basic() {
    debug_assert_eq_float!(0.0, 0.0);
    debug_assert_eq_float!(0.0, 0.0; "not eq");
    debug_assert_eq_float!(0.0, 0.0, 1e-7);
    debug_assert_eq_float!(0.0, 0.0, 1e-7; "not eq");
    debug_assert_eq_float!(f32::NEG_INFINITY, f32::NEG_INFINITY);
    debug_assert_eq_float!(f64::NEG_INFINITY, f64::NEG_INFINITY; "not eq");
    debug_assert_eq_float!(0.0, f64::MIN_POSITIVE, f64::MIN_POSITIVE * 2.0);
}

#[cfg(debug_assertions)]
#[test]
#[should_panic]
fn should_panic_not_release() {
    debug_assert_eq_float!(0.0, 0.1);
}

#[cfg(not(debug_assertions))]
#[test]
fn should_panic_not_release() {
    debug_assert_eq_float!(0.0, 0.1);
}
