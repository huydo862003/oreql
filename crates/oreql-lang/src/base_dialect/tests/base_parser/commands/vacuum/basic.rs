use super::*;

#[test]
fn base__vacuum__should_parse() {
  assert_tree!(
    "VACUUM",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM"))"#
  );
}
