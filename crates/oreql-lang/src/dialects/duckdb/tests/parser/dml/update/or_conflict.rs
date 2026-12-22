use super::*;

#[test]
fn duckdb__update__or_abort__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "UPDATE OR ABORT t SET a = 1",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordAbort "ABORT")
  (TableExpression
    (Whitespace " ")
    (Identifier "t"))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

#[test]
fn duckdb__update__or_fail__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "UPDATE OR FAIL t SET a = 1",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordFail "FAIL")
  (TableExpression
    (Whitespace " ")
    (Identifier "t"))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

#[test]
fn duckdb__update__or_ignore__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "UPDATE OR IGNORE t SET a = 1",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordIgnore "IGNORE")
  (TableExpression
    (Whitespace " ")
    (Identifier "t"))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

#[test]
fn duckdb__update__or_replace__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "UPDATE OR REPLACE t SET a = 1",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (TableExpression
    (Whitespace " ")
    (Identifier "t"))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}
