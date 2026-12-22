use super::*;

/// Redshift MINUS set operation (synonym for EXCEPT)
#[test]
fn redshift__select__minus__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT 1 MINUS SELECT 2",
    r#"(ExceptExpression
  (SelectStatement
    (SelectClause
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1")))))
  (Whitespace " ")
  (KeywordMinus "MINUS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "2"))))))"#
  );
}
