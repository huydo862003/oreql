use super::*;

#[test]
fn sqlite__vacuum__main_into_file__should_parse() {
  assert_tree!(
    SqliteDialect,
    "VACUUM main INTO '/tmp/backup.db'",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM")
  (Whitespace " ")
  (Identifier "main")
  (Whitespace " ")
  (KeywordInto "INTO")
  (StringLiteral
    (Whitespace " ")
    (String "'/tmp/backup.db'")))"#
  );
}

#[test]
fn sqlite__vacuum__default_schema_into_file__should_parse() {
  assert_tree!(
    SqliteDialect,
    "VACUUM INTO 'exported.db'",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM")
  (Whitespace " ")
  (KeywordInto "INTO")
  (StringLiteral
    (Whitespace " ")
    (String "'exported.db'")))"#
  );
}
