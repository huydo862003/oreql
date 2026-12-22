use super::*;

/// Trino CREATE SCHEMA [IF NOT EXISTS] s [WITH (key = val)]
#[test]
fn trino__create_schema__with_options__should_parse() {
  assert_tree!(
    TrinoDialect,
    "CREATE SCHEMA IF NOT EXISTS s WITH (location = 's3://bucket')",
    r#"(CreateSchemaStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSchema "SCHEMA")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "s")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (LParen "(")
  (Identifier "location")
  (Whitespace " ")
  (Eq "=")
  (StringLiteral
    (Whitespace " ")
    (String "'s3://bucket'"))
  (RParen ")"))"#
  );
}
