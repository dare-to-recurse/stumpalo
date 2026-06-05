#[test]
#[cfg_attr(
    miri,
    ignore = "trybuild uses filesystem APIs blocked by Miri isolation"
)]
fn ui_compile_fail() {
    let t = trybuild::TestCases::new();
    t.compile_fail("tests/ui/*.rs");
}

#[test]
#[cfg_attr(
    miri,
    ignore = "trybuild uses filesystem APIs blocked by Miri isolation"
)]
fn ui_pass() {
    let t = trybuild::TestCases::new();
    t.pass("tests/ui/pass/*.rs");
}
