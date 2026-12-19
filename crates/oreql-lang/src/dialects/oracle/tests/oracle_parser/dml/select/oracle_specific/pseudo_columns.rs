use super::*;

/// SELECT from DUAL with SYSDATE
#[test]
fn oracle__select__sysdate__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT SYSDATE FROM DUAL",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "SYSDATE")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "DUAL")))))"#
  );
}

/// ROWNUM pseudo-column
#[test]
fn oracle__select__rownum__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT ROWNUM, a FROM t WHERE ROWNUM <= 10",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "ROWNUM"))
    (Comma ",")
    (Whitespace " ")
    (KeywordA "a"))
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
      (Identifier "ROWNUM")
      (Operator
        (Whitespace " ")
        (Lte "<="))
      (NumberLiteral
        (Whitespace " ")
        (Number "10")))))"#
  );
}

/// Sequence NEXTVAL
#[test]
fn oracle__select__sequence_nextval__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT seq1.NEXTVAL FROM DUAL",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "seq1")
      (Dot ".")
      (Identifier "NEXTVAL")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "DUAL")))))"#
  );
}
