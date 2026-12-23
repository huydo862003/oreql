use super::*;

#[test]
fn duckdb__detach__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "DETACH mydb",
    r#"(DetachStatement
  (KeywordDetach "DETACH")
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}

#[test]
fn duckdb__detach__if_exists__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "DETACH IF EXISTS mydb",
    r#"(DetachStatement
  (KeywordDetach "DETACH")
  (Whitespace " ")
  (KeywordIf "IF")
  (Whitespace " ")
  (KeywordExists "EXISTS")
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}
