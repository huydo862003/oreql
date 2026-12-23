use super::*;

#[test]
fn mysql__declare__variable__should_parse() {
  assert_tree!(
    MysqlDialect,
    "DECLARE x INT DEFAULT 0",
    r#"(DeclareStatement
  (KeywordDeclare "DECLARE")
  (Whitespace " ")
  (Identifier "x")
  (DataType
    (Whitespace " ")
    (KeywordInt "INT"))
  (Whitespace " ")
  (KeywordDefault "DEFAULT")
  (NumberLiteral
    (Whitespace " ")
    (Number "0")))"#
  );
}

#[test]
fn mysql__declare__cursor__should_parse() {
  assert_tree!(
    MysqlDialect,
    "DECLARE cur CURSOR FOR SELECT id FROM t",
    r#"(DeclareStatement
  (KeywordDeclare "DECLARE")
  (Whitespace " ")
  (Identifier "cur")
  (Whitespace " ")
  (KeywordCursor "CURSOR")
  (Whitespace " ")
  (KeywordFor "FOR")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "id")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}
