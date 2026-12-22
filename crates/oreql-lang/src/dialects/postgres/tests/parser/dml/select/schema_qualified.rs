use super::*;

/// SELECT with schema-qualified table
#[test]
fn postgres__select__schema_qualified_table__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a FROM public.t",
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
      (DotExpression
        (Whitespace " ")
        (KeywordPublic "public")
        (Dot ".")
        (Identifier "t")))))"#
  );
}

#[test]
fn postgres__select__schema_qualified__deep__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a FROM catalog1.public.t",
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
      (DotExpression
        (Whitespace " ")
        (Identifier "catalog1")
        (Dot ".")
        (KeywordPublic "public")
        (Dot ".")
        (Identifier "t")))))"#
  );
}

#[test]
fn postgres__select__schema_qualified__join__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a FROM public.t JOIN public.s ON t.id = s.id",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (DotExpression
          (Whitespace " ")
          (KeywordPublic "public")
          (Dot ".")
          (Identifier "t")))
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (DotExpression
          (Whitespace " ")
          (KeywordPublic "public")
          (Dot ".")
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
fn postgres__select__schema_qualified__multi_col__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a, b FROM myschema.t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")
      (Comma ",")
      (Whitespace " ")
      (Identifier "b")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "myschema")
        (Dot ".")
        (Identifier "t")))))"#
  );
}

#[test]
fn postgres__select__schema_qualified__with_alias__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT a FROM public.users u WHERE u.active = true",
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
      (TableAliasExpression
        (DotExpression
          (Whitespace " ")
          (KeywordPublic "public")
          (Dot ".")
          (Identifier "users"))
        (Whitespace " ")
        (Identifier "u"))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "u")
        (Dot ".")
        (Identifier "active"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (BooleanLiteral
        (Whitespace " ")
        (KeywordTrue "true")))))"#
  );
}
