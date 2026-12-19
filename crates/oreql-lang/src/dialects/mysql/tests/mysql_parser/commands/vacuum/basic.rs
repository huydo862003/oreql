use super::*;

/// VACUUM with no arguments
#[test]
fn mysql__vacuum__basic__should_parse() {
  assert_tree!(
    MysqlDialect,
    "VACUUM",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM"))"#
  );
}

/// VACUUM a specific table
#[test]
fn mysql__vacuum__table__should_parse() {
  assert_tree!(
    MysqlDialect,
    "VACUUM t",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM")
  (TableReference
    (Whitespace " ")
    (Identifier "t")))"#
  );
}
