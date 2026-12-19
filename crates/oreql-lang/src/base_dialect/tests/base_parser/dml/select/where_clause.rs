use super::*;

use crate::types::OreqlDiagnosticKind;

/// SELECT with WHERE equality condition
#[test]
fn base__select__with_where_equality__should_parse() {
  assert_tree!(
    "SELECT x FROM t WHERE x > 0",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "x")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t"))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "x")
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0")))))"#
  );
}

/// WHERE with AND condition
#[test]
fn base__select__with_where_and__should_parse() {
  assert_tree!(
    "SELECT a FROM t WHERE a > 0 AND b < 10",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t"))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (BinaryExpression
        (Whitespace " ")
        (Identifier "a")
        (Operator
          (Whitespace " ")
          (Gt ">"))
        (NumberLiteral
          (Whitespace " ")
          (Number "0")))
      (Operator
        (Whitespace " ")
        (KeywordAnd "AND"))
      (BinaryExpression
        (Whitespace " ")
        (Identifier "b")
        (Operator
          (Whitespace " ")
          (Lt "<"))
        (NumberLiteral
          (Whitespace " ")
          (Number "10"))))))"#
  );
}

/// WHERE with OR condition
#[test]
fn base__select__with_where_or__should_parse() {
  assert_tree!(
    "SELECT a FROM t WHERE a = 1 OR a = 2",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t"))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (BinaryExpression
        (Whitespace " ")
        (Identifier "a")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (NumberLiteral
          (Whitespace " ")
          (Number "1")))
      (Operator
        (Whitespace " ")
        (KeywordOr "OR"))
      (BinaryExpression
        (Whitespace " ")
        (Identifier "a")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (NumberLiteral
          (Whitespace " ")
          (Number "2"))))))"#
  );
}

/// Duplicate WHERE wraps the second WHERE in an ErrorNode
#[test]
fn base__select__with_duplicate_where__should_parse() {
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
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t"))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "x")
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
fn base__select__with_where_after_group_by__should_parse() {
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
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t"))))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (Whitespace " ")
    (Identifier "a"))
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
