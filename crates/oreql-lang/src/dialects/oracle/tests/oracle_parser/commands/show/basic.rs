use super::*;

#[test]
fn oracle__show__tables__should_parse() {
  assert_tree!(
    OracleDialect,
    "SHOW TABLES",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "TABLES"))"#
  );
}
