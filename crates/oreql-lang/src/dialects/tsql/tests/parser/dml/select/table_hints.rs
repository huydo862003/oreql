use super::*;

/// T-SQL multiple table hints - UPDLOCK and HOLDLOCK together
#[test]
fn tsql__dml__multiple_table_hints__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT * FROM t WITH (UPDLOCK, HOLDLOCK)",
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
      (TableWithExpression
        (Whitespace " ")
        (Identifier "t")
        (WithProperty
          (Whitespace " ")
          (KeywordWith "WITH")
          (Whitespace " ")
          (LParen "(")
          (Identifier "UPDLOCK")
          (Comma ",")
          (Whitespace " ")
          (Identifier "HOLDLOCK")
          (RParen ")"))))))"#
  );
}

/// T-SQL `WITH (NOLOCK)` table hint: common hint to avoid shared locks
#[test]
fn tsql__select__with_nolock__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT * FROM orders WITH (NOLOCK)",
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
      (TableWithExpression
        (Whitespace " ")
        (Identifier "orders")
        (WithProperty
          (Whitespace " ")
          (KeywordWith "WITH")
          (Whitespace " ")
          (LParen "(")
          (KeywordNolock "NOLOCK")
          (RParen ")"))))))"#
  );
}
