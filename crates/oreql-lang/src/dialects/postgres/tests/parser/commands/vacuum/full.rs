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
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn postgres__vacuum__full_verbose__should_parse() {
  assert_tree!(
    PostgresDialect,
    "VACUUM FULL VERBOSE t",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM")
  (Whitespace " ")
  (KeywordFull "FULL")
  (Whitespace " ")
  (KeywordVerbose "VERBOSE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn postgres__vacuum__full_schema_qualified__should_parse() {
  assert_tree!(
    PostgresDialect,
    "VACUUM FULL myschema.t",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM")
  (Whitespace " ")
  (KeywordFull "FULL")
  (DotExpression
    (Whitespace " ")
    (Identifier "myschema")
    (Dot ".")
    (Identifier "t")))"#
  );
}
