use apsl_artifact::{check, Check};
use apsl_parse::parse_str;

#[test]
fn rejects_duplicate_contract_names_before_artifact_construction() {
    let program = parse_str(
        "duplicate : Int -> Int\n  cx O(1) idem\n\n\
         duplicate : Int -> Int\n  cx O(1) idem\n\n\
         graph pipeline : Int -> Int\n  flow in -> duplicate -> out\n",
    )
    .expect("fixture parses");

    let errors = check(&program, &[]).expect_err("duplicate identity must be ambiguous");
    assert!(errors.iter().any(|error| error
        .to_string()
        .contains("duplicate declaration `duplicate`")));
}

#[test]
fn state_check_rejects_a_fixed_default_outside_its_declared_type() {
    let program = parse_str(
        "type Endpoint = String\n\n\
         service : Int -> Int\n  state endpoint : Endpoint = 42\n  cx O(1) idem\n",
    )
    .expect("fixture parses");

    let errors = check(&program, &[Check::State]).expect_err("invalid fixed state must fail");
    assert!(errors.iter().any(|error| error
        .to_string()
        .contains("fixed default does not inhabit `Endpoint`")));
}

#[test]
fn nominal_check_rejects_structurally_equal_alias_changes() {
    let program = parse_str(
        "type Source = String\n\n\
         type Target = String\n\n\
         produce : Int -> Source\n  cx O(1) idem\n\n\
         consume : Target -> Int\n  cx O(1) idem\n\n\
         graph pipeline : Int -> Int\n  flow in -> produce -> consume -> out\n",
    )
    .expect("fixture parses");

    let errors = check(&program, &[Check::Nominal]).expect_err("nominal mismatch must fail");
    assert!(errors
        .iter()
        .any(|error| error.to_string().contains("nominal:")
            && error.to_string().contains("Source")
            && error.to_string().contains("Target")));
}

#[test]
fn restricted_check_rejects_capability_widening_and_implies_nominal() {
    let program = parse_str(
        "type Capability = String\n\n\
         type Narrow <: Capability = String\n\n\
         produce : Int -> Capability\n  cx O(1) idem\n\n\
         consume : Narrow -> Int\n  cx O(1) idem\n\n\
         graph pipeline : Int -> Int\n  flow in -> produce -> consume -> out\n",
    )
    .expect("fixture parses");

    let errors = check(&program, &[Check::Restricted]).expect_err("capability widening must fail");
    assert!(errors
        .iter()
        .any(|error| error.to_string().contains("restricted:")
            && error.to_string().contains("Capability")
            && error.to_string().contains("Narrow")));
}

#[test]
fn restricted_check_accepts_monotonic_narrowing() {
    let program = parse_str(
        "type Capability = String\n\n\
         type Narrow <: Capability = String\n\n\
         produce : Int -> Narrow\n  cx O(1) idem\n\n\
         consume : Capability -> Int\n  cx O(1) idem\n\n\
         graph pipeline : Int -> Int\n  flow in -> produce -> consume -> out\n",
    )
    .expect("fixture parses");

    check(&program, &[Check::Restricted]).expect("narrowing must remain admissible");
}

#[test]
fn strict_check_rejects_duplicate_alias_structures() {
    let program = parse_str("type Alpha = String\n\ntype Beta = String\n").expect("fixture parses");

    let errors = check(&program, &[Check::Strict]).expect_err("coarse aliases must fail");
    assert!(errors
        .iter()
        .any(|error| error.to_string().contains("strict: aliases Alpha, Beta")));
}

#[test]
fn rooted_check_rejects_bare_world_and_disconnected_nodes() {
    let program = parse_str(
        "type Root = { value: Int }\n\n\
         bare : World -> World\n  cx O(1) idem\n\n\
         isolated : World<Root> -> World<Root>\n  cx O(1) idem\n",
    )
    .expect("fixture parses");

    let errors = check(&program, &[Check::Rooted]).expect_err("rooted violations must fail");
    assert!(errors
        .iter()
        .any(|error| error.to_string().contains("bare World")));
    assert!(errors
        .iter()
        .any(|error| error.to_string().contains("disconnected components")));
}
