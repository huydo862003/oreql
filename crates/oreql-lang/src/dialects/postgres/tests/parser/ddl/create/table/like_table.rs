use super::*;

#[test]
fn postgres__create_table__like_table__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t2 (LIKE t1)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t2")
  (Whitespace " ")
  (LParen "(")
  (TableCopyClause
    (KeywordLike "LIKE")
    (Whitespace " ")
    (Identifier "t1"))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__create_table__like_table_all__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (LIKE src INCLUDING ALL)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (TableCopyClause
    (KeywordLike "LIKE")
    (Whitespace " ")
    (Identifier "src")
    (Whitespace " ")
    (KeywordIncluding "INCLUDING")
    (Whitespace " ")
    (KeywordAll "ALL"))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__create_table__like_table_schema_qualified__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE t (LIKE myschema.src INCLUDING DEFAULTS)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (TableCopyClause
    (KeywordLike "LIKE")
    (DotExpression
      (Whitespace " ")
      (Identifier "myschema")
      (Dot ".")
      (Identifier "src"))
    (Whitespace " ")
    (KeywordIncluding "INCLUDING")
    (Whitespace " ")
    (Identifier "DEFAULTS"))
  (RParen ")"))"#
  );
}
