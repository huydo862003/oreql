use super::*;

use crate::types::OreqlDiagnosticKind;

/// Duplicate WHERE wraps the second WHERE in an ErrorNode
#[test]
fn select_duplicate_where_produces_error() {
  assert_tree!(
    "SELECT a FROM t WHERE x > 0 WHERE y > 0",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "x"))
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0"))))
  (ErrorNode
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (Whitespace " ")
    (Identifier "y")
    (Whitespace " ")
    (Gt ">")
    (Whitespace " ")
    (Number "0")))"#,
    vec![OreqlDiagnosticKind::UnexpectedToken]
  );
}

/// WHERE after GROUP BY wraps trailing tokens in an ErrorNode
#[test]
fn select_where_after_group_by_produces_error() {
  assert_tree!(
    "SELECT a FROM t GROUP BY a WHERE x > 0",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (ErrorNode
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (Whitespace " ")
    (Identifier "x")
    (Whitespace " ")
    (Gt ">")
    (Whitespace " ")
    (Number "0")))"#,
    vec![OreqlDiagnosticKind::UnexpectedToken]
  );
}
