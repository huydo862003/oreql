use super::*;

/// Oracle MINUS set operation
#[test]
fn oracle__select__minus__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT a FROM t1 MINUS SELECT a FROM t2",
    r#"(ExceptExpression
  (SelectStatement
    (SelectClause
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (KeywordA "a")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t1"))))
  (Whitespace " ")
  (KeywordExcept "MINUS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (KeywordA "a")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t2")))))"#
  );
}
