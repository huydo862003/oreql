use super::*;

#[test]
fn sqlite__vacuum__main_into_file__should_parse() {
  assert_tree!(
    SqliteDialect,
    "VACUUM main INTO '/tmp/backup.db'",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM")
  (TableReference
    (Whitespace " ")
    (Identifier "main"))
  (Whitespace " ")
  (KeywordInto "INTO")
  (StringLiteral
    (Whitespace " ")
    (String "'/tmp/backup.db'")))"#
  );
}
