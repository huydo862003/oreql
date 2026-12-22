use super::*;

/// PREPARE name AS statement - ISO SQL dynamic SQL
#[test]
fn base__prepare__simple__should_parse() {
  assert_tree!(
    "PREPARE stmt AS SELECT 1",
    r#"(PrepareStatement
  (KeywordPrepare "PREPARE")
  (Whitespace " ")
  (Identifier "stmt")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}

/// PREPARE without AS
#[test]
fn base__prepare__without_as__should_parse() {
  assert_tree!(
    "PREPARE my_query SELECT * FROM t",
    r#"(PrepareStatement
  (KeywordPrepare "PREPARE")
  (Whitespace " ")
  (Identifier "my_query")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (StarExpression
          (Whitespace " ")
          (Star "*"))))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}

/// PREPARE name FROM statement - Trino / MySQL style
#[test]
fn base__prepare__from__should_parse() {
  assert_tree!(
    "PREPARE stmt FROM SELECT 1",
    r#"(PrepareStatement
  (KeywordPrepare "PREPARE")
  (Whitespace " ")
  (Identifier "stmt")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}
