use super::*;

#[test]
fn tsql__create_index__filtered_with_options_on_filegroup__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE UNIQUE NONCLUSTERED INDEX ix_users_email ON dbo.users (email) WHERE deleted_at IS NULL WITH (ONLINE = ON, FILLFACTOR = 80) ON [PRIMARY]",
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
  (Identifier "ix_users_email")
  (Whitespace " ")
  (KeywordOn "ON")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "users"))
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
      (Identifier "deleted_at")
      (Whitespace " ")
      (KeywordIs "IS")
      (NullLiteral
        (Whitespace " ")
        (KeywordNull "NULL"))))
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (KeywordOnline "ONLINE")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (Whitespace " ")
      (KeywordOn "ON"))
    (Comma ",")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "FILLFACTOR")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "80")))
    (RParen ")"))
  (FilegroupProperty
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (Identifier "[PRIMARY]")))"#
  );
}
