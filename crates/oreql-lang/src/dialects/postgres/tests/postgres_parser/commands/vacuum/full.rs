use super::*;

/// VACUUM FULL t
#[test]
fn postgres__vacuum__full_table__should_parse() {
  assert_tree!(
    PostgresDialect,
    "VACUUM FULL t",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM")
  (Whitespace " ")
  (KeywordFull "FULL")
  (TableReference
    (Whitespace " ")
    (Identifier "t")))"#
  );
}
