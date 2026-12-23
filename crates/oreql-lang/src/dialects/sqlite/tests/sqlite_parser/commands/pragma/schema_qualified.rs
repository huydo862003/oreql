use super::*;

/// PRAGMA with schema-qualified name reads from a named schema
#[test]
fn sqlite__pragma_statement__with_schema_qualified_read_form__should_parse() {
  assert_tree!(
    SqliteDialect,
    "PRAGMA main.cache_size",
    r#"(PragmaStatement
  (KeywordPragma "PRAGMA")
  (DotExpression
    (Whitespace " ")
    (Identifier "main")
    (Dot ".")
    (Identifier "cache_size")))"#
  );
}

/// PRAGMA with schema-qualified name in function-call form reads from a named schema
#[test]
fn sqlite__pragma_statement__with_schema_qualified_function_call_form__should_parse() {
  assert_tree!(
    SqliteDialect,
    "PRAGMA main.table_info('t')",
    r#"(PragmaStatement
  (KeywordPragma "PRAGMA")
  (CallExpression
    (DotExpression
      (Whitespace " ")
      (Identifier "main")
      (Dot ".")
      (Identifier "table_info"))
    (LParen "(")
    (StringLiteral
      (String "'t'"))
    (RParen ")")))"#
  );
}

/// PRAGMA with schema-qualified name and assignment sets a value in a named schema
#[test]
fn sqlite__pragma_statement__with_schema_qualified_assignment_form__should_parse() {
  assert_tree!(
    SqliteDialect,
    "PRAGMA main.cache_size = 2000",
    r#"(PragmaStatement
  (KeywordPragma "PRAGMA")
  (DotExpression
    (Whitespace " ")
    (Identifier "main")
    (Dot ".")
    (Identifier "cache_size"))
  (Whitespace " ")
  (Eq "=")
  (NumberLiteral
    (Whitespace " ")
    (Number "2000")))"#
  );
}
