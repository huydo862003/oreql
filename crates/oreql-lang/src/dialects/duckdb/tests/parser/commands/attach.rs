use super::*;

#[test]
fn duckdb__attach__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "ATTACH 'mydb.db'",
    r#"(AttachStatement
  (KeywordAttach "ATTACH")
  (StringLiteral
    (Whitespace " ")
    (String "'mydb.db'")))"#
  );
}

#[test]
fn duckdb__attach__with_alias__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "ATTACH 'mydb.db' AS mydb",
    r#"(AttachStatement
  (KeywordAttach "ATTACH")
  (StringLiteral
    (Whitespace " ")
    (String "'mydb.db'"))
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}

#[test]
fn duckdb__attach__if_not_exists__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "ATTACH IF NOT EXISTS 'mydb.db' AS mydb",
    r#"(AttachStatement
  (KeywordAttach "ATTACH")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (StringLiteral
    (Whitespace " ")
    (String "'mydb.db'"))
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}

#[test]
fn duckdb__attach__read_only__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "ATTACH 'mydb.db' AS mydb (READ_ONLY)",
    r#"(AttachStatement
  (KeywordAttach "ATTACH")
  (StringLiteral
    (Whitespace " ")
    (String "'mydb.db'"))
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "mydb")
  (Whitespace " ")
  (LParen "(")
  (Identifier "READ_ONLY")
  (RParen ")"))"#
  );
}

#[test]
fn duckdb__attach__readonly__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "ATTACH 'other.db' AS other READ_ONLY",
    r#"(ErrorNode
  (Whitespace " ")
  (Identifier "READ_ONLY"))"#
  );
}
