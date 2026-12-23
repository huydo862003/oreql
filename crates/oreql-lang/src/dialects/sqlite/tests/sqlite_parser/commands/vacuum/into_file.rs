use super::*;

#[test]
fn sqlite__vacuum__schema_into_file__should_parse() {
  assert_tree!(
    SqliteDialect,
    "VACUUM attached INTO '/tmp/attached_backup.db'",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM")
  (Whitespace " ")
  (Identifier "attached")
  (Whitespace " ")
  (KeywordInto "INTO")
  (StringLiteral
    (Whitespace " ")
    (String "'/tmp/attached_backup.db'")))"#
  );
}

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
