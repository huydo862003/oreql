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
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "SYSDATE")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "DUAL"))))"#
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
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "ROWNUM")
      (Comma ",")
      (Whitespace " ")
      (KeywordA "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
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

/// ROWID and ORA_ROWSCN pseudo-columns
#[test]
fn oracle__select__rowid_ora_rowscn__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT ROWID, ORA_ROWSCN FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (KeywordRowid "ROWID")
      (Comma ",")
      (Whitespace " ")
      (Identifier "ORA_ROWSCN")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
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
    (SelectExpressionList
      (DotExpression
        (Whitespace " ")
        (Identifier "seq1")
        (Dot ".")
        (Identifier "NEXTVAL"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "DUAL"))))"#
  );
}
