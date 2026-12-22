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
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn postgres__vacuum__schema_qualified__should_parse() {
  assert_tree!(
    PostgresDialect,
    "VACUUM myschema.t",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM")
  (DotExpression
    (Whitespace " ")
    (Identifier "myschema")
    (Dot ".")
    (Identifier "t")))"#
  );
}
