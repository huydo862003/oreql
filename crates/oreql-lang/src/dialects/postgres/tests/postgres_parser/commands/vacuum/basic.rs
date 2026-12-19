use super::*;

/// VACUUM with no arguments
#[test]
fn postgres__vacuum__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "VACUUM",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM"))"#
  );
}

/// VACUUM a specific table
#[test]
fn postgres__vacuum__table__should_parse() {
  assert_tree!(
    PostgresDialect,
    "VACUUM t",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM")
  (TableReference
    (Whitespace " ")
    (Identifier "t")))"#
  );
}
