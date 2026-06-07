use assert_eq_float::assert_eq_float;

#[test]
fn basic() {
    assert_eq_float!(0.0f32, 0.0f32);
    assert_eq_float!(0.0f64, 0.0f64);

    assert_eq_float!(f32::INFINITY, f32::INFINITY);
    assert_eq_float!(f64::INFINITY, f64::INFINITY);
    assert_eq_float!(f32::NEG_INFINITY, f32::NEG_INFINITY);
    assert_eq_float!(f64::NEG_INFINITY, f64::NEG_INFINITY);
}

#[test]
fn default_error_ok() {
    assert_eq_float!(0.0, 0.0);
    assert_eq_float!(f64::INFINITY, f64::INFINITY);
    assert_eq_float!(f64::NEG_INFINITY, f64::NEG_INFINITY);

    assert_eq_float!(1.0f32, 1.0f32);
    assert_eq_float!(1.1f32, 1.1f32);
    assert_eq_float!(100.001f32, 100.001f32);

    assert_eq_float!(1.0f64, 1.0f64);
    assert_eq_float!(1.1f64, 1.1f64);
    assert_eq_float!(100.001f64, 100.001f64);
    assert_eq_float!(-1001.1001f64, -1001.1001f64);

    assert_ne!(1.1 + 0.1, 1.2);
    assert_eq_float!(1.1 + 0.1, 1.2);

    assert_ne!(1e100 + 2e100, 3e100);
    assert_eq_float!(1e100 + 2e100, 3e100; "not equal");
}

#[test]
fn custom_error_ok() {
    assert_eq_float!(0.0, 0.0, 1e-7);
    assert_eq_float!(f64::INFINITY, f64::INFINITY, 1e-7);
    assert_eq_float!(f64::NEG_INFINITY, f64::NEG_INFINITY, 1e-7);
    assert_eq_float!(0.0, f64::MIN_POSITIVE, f64::MIN_POSITIVE * 2.0);

    assert_eq_float!(1.0f32, 1.0f32, 1e-7);
    assert_eq_float!(1.1f32, 1.1f32, 1e-7);
    assert_eq_float!(100.001f32, 100.001f32, 1e-7);

    assert_eq_float!(1.0f64, 1.0f64, 1e-7);
    assert_eq_float!(1.1f64, 1.1f64, 1e-7);
    assert_eq_float!(100.001f64, 100.001f64, 1e-7);
    assert_eq_float!(-1001.1001f64, -1001.1001f64, 1e-7);

    assert_ne!(1.1 + 0.1, 1.2);
    assert_eq_float!(1.1 + 0.1, 1.2, 1e-7);

    assert_ne!(1e100 + 2e100, 3e100);
    assert_eq_float!(1e100 + 2e100, 3e100, 1e90; "not equal");
}

#[test]
#[should_panic]
fn custom_error_not_ok() {
    assert_eq_float!(1e100 + 2e100, 3e100, 1e-7);
}

#[test]
#[should_panic]
fn nan_eq_nan() {
    assert_eq_float!(f64::NAN, f64::NAN);
}

#[test]
#[should_panic]
fn nan_eq_number() {
    assert_eq_float!(f64::NAN, 1.0);
}

#[test]
#[should_panic]
fn infinity_eq_neg_infinity() {
    assert_eq_float!(f64::INFINITY, f64::NEG_INFINITY);
}

#[test]
#[should_panic]
fn zero_eq_min_positive() {
    assert_eq_float!(0.0, f64::MIN_POSITIVE);
}

#[test]
#[should_panic]
fn custom_error_threshold_not_ok() {
    assert_eq_float!(0.0, f64::MIN_POSITIVE, f64::MIN_POSITIVE);
}
