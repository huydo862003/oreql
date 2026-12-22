use super::*;

#[test]
fn hive__truncate_table__if_exists__should_parse() {
  assert_tree!(
    HiveDialect,
    "TRUNCATE TABLE IF EXISTS t",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
