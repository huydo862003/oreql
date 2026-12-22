use super::*;

#[test]
fn tsql__delete__alias_from_join__should_parse() {
  assert_tree!(
    TsqlDialect,
    "DELETE t FROM dbo.t t INNER JOIN dbo.src s ON t.id = s.id",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (Whitespace " ")
  (Identifier "t")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (TableAliasExpression
          (DotExpression
            (Whitespace " ")
            (Identifier "dbo")
            (Dot ".")
            (Identifier "t"))
          (Whitespace " ")
          (Identifier "t")))
      (Whitespace " ")
      (KeywordInner "INNER")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (TableAliasExpression
          (DotExpression
            (Whitespace " ")
            (Identifier "dbo")
            (Dot ".")
            (Identifier "src"))
          (Whitespace " ")
          (Identifier "s")))
      (JoinOnClause
        (Whitespace " ")
        (KeywordOn "ON")
        (BinaryExpression
          (DotExpression
            (Whitespace " ")
            (Identifier "t")
            (Dot ".")
            (Identifier "id"))
          (Operator
            (Whitespace " ")
            (Eq "="))
          (DotExpression
            (Whitespace " ")
            (Identifier "s")
            (Dot ".")
            (Identifier "id")))))))"#
  );
}

#[test]
fn tsql__delete__basic__should_parse() {
  assert_tree!(
    TsqlDialect,
    "DELETE FROM t WHERE id = 1",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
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
      (Identifier "id")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

#[test]
fn tsql__dml__delete__join__with_where__should_parse() {
  assert_tree!(
    TsqlDialect,
    "DELETE t FROM dbo.t t INNER JOIN dbo.src s ON t.id = s.id WHERE 1 = 1",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (Whitespace " ")
  (Identifier "t")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (TableAliasExpression
          (DotExpression
            (Whitespace " ")
            (Identifier "dbo")
            (Dot ".")
            (Identifier "t"))
          (Whitespace " ")
          (Identifier "t")))
      (Whitespace " ")
      (KeywordInner "INNER")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (TableAliasExpression
          (DotExpression
            (Whitespace " ")
            (Identifier "dbo")
            (Dot ".")
            (Identifier "src"))
          (Whitespace " ")
          (Identifier "s")))
      (JoinOnClause
        (Whitespace " ")
        (KeywordOn "ON")
        (BinaryExpression
          (DotExpression
            (Whitespace " ")
            (Identifier "t")
            (Dot ".")
            (Identifier "id"))
          (Operator
            (Whitespace " ")
            (Eq "="))
          (DotExpression
            (Whitespace " ")
            (Identifier "s")
            (Dot ".")
            (Identifier "id"))))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}
