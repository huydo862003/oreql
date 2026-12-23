use super::*;

/// CREATE TABLE with schema-qualified name
#[test]
fn postgres__create_table__schema_qualified__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TABLE public.t (a INTEGER)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (DotExpression
    (Whitespace " ")
    (KeywordPublic "public")
    (Dot ".")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInteger "INTEGER")))
  (RParen ")"))"#
  );
}
