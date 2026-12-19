use super::*;

#[test]
fn tsql__create_index__unique_partial__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE UNIQUE NONCLUSTERED INDEX ix_u_partial ON dbo.t (email) WHERE email IS NOT NULL",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordUnique "UNIQUE")
  (IndexTypeModifier
    (Whitespace " ")
    (KeywordNonclustered "NONCLUSTERED"))
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "ix_u_partial")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "email"))
  (RParen ")")
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (IsExpression
      (Whitespace " ")
      (Identifier "email")
      (Whitespace " ")
      (KeywordIs "IS")
      (Whitespace " ")
      (KeywordNot "NOT")
      (NullLiteral
        (Whitespace " ")
        (KeywordNull "NULL")))))"#
  );
}

#[test]
fn tsql__create_index__partitioned_and_compression__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE NONCLUSTERED INDEX ix_comp ON dbo.t (a) WITH (DATA_COMPRESSION = PAGE, MAXDOP = 4) ON ps_range (dt)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (IndexTypeModifier
    (Whitespace " ")
    (KeywordNonclustered "NONCLUSTERED"))
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "ix_comp")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "a"))
  (RParen ")")
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "DATA_COMPRESSION")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (Whitespace " ")
      (Identifier "PAGE"))
    (Comma ",")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "MAXDOP")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "4")))
    (RParen ")"))
  (FilegroupProperty
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (Identifier "ps_range")
    (Whitespace " ")
    (LParen "(")
    (Identifier "dt")
    (RParen ")")))"#
  );
}
