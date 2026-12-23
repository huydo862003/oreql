use super::*;

#[test]
fn redshift__select__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT a FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn redshift__select__star__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT * FROM t",
    r#"(SelectStatement
  (SelectClause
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
      (Identifier "t"))))"#
  );
}

#[test]
fn redshift__select__distinct__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT DISTINCT dept FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SetQuantifier
      (Whitespace " ")
      (KeywordDistinct "DISTINCT"))
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "dept")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn redshift__select__all_explicit__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT ALL a FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SetQuantifier
      (Whitespace " ")
      (KeywordAll "ALL"))
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn redshift__select__alias__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT a AS col FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (AliasExpression
        (Whitespace " ")
        (Identifier "a")
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "col"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn redshift__select__no_from__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT 1 + 1",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (BinaryExpression
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))
        (Operator
          (Whitespace " ")
          (Plus "+"))
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#
  );
}

#[test]
fn redshift__select__with_comment__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT /* comment */ a FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (BlockComment "/* comment */")
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
