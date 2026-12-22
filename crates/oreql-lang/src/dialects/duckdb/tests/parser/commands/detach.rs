use super::*;

#[test]
fn duckdb__detach__database__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "DETACH DATABASE mydb",
    r#"(DetachStatement
  (KeywordDetach "DETACH")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}

#[test]
fn duckdb__detach__database__if_exists__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "DETACH DATABASE IF EXISTS mydb",
    r#"(DetachStatement
  (KeywordDetach "DETACH")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}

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
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}
