use super::*;

#[test]
fn oracle__select__star__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (StarExpression
      (Whitespace " ")
      (Star "*")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}

#[test]
fn oracle__select__columns__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT a, b FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (Whitespace " ")
    (KeywordA "a")
    (Comma ",")
    (ColumnReference
      (Whitespace " ")
      (Identifier "b")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}

#[test]
fn oracle__select__alias__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT a AS col1 FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (AliasExpression
      (Whitespace " ")
      (KeywordA "a")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (Identifier "col1")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}
