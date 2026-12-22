use super::*;

/// MySQL SELECT INTO OUTFILE 'path'
#[test]
fn mysql__select__into_outfile__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT a FROM t INTO OUTFILE '/tmp/out.csv'",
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
      (Identifier "t")))
  (OutfileClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (KeywordOutfile "OUTFILE")
    (Whitespace " ")
    (String "'/tmp/out.csv'")))"#
  );
}

/// MySQL SELECT INTO DUMPFILE 'path': binary dump to file
#[test]
fn mysql__select__into_dumpfile__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT a FROM t INTO DUMPFILE '/tmp/out.bin'",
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
      (Identifier "t")))
  (DumpfileClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (KeywordDumpfile "DUMPFILE")
    (Whitespace " ")
    (String "'/tmp/out.bin'")))"#
  );
}

/// MySQL SELECT INTO user variables
#[test]
fn mysql__select__into_variables__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT a, b INTO @var1, @var2 FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")
      (Comma ",")
      (Whitespace " ")
      (Identifier "b")))
  (MysqlSelectIntoVariablesClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (At "@")
    (Identifier "var1")
    (Comma ",")
    (Whitespace " ")
    (At "@")
    (Identifier "var2"))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
