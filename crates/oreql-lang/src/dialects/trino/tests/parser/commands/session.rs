use super::*;

/// Trino `SET SESSION property = 'value'`: set a session property
///
/// Parser gap: SESSION is consumed by the SET handler but the property
/// assignment is not recognised: it lands in an ErrorNode
#[test]
fn trino__set_session__should_parse() {
  assert_tree!(
    TrinoDialect,
    "SET SESSION property = 'value'",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordSession "SESSION")
  (Whitespace " ")
  (Identifier "property")
  (Whitespace " ")
  (Eq "=")
  (StringLiteral
    (Whitespace " ")
    (String "'value'")))"#
  );
}

/// Trino `RESET SESSION property`: reset a session property to its default
#[test]
fn trino__reset_session__should_parse() {
  assert_tree!(
    TrinoDialect,
    "RESET SESSION property",
    r#"(ResetStatement
  (KeywordReset "RESET")
  (Whitespace " ")
  (KeywordSession "SESSION")
  (Whitespace " ")
  (Identifier "property"))"#
  );
}

/// Trino `USE mycatalog.myschema`: set default catalog and schema
#[test]
fn trino__use__catalog_schema__should_parse() {
  assert_tree!(
    TrinoDialect,
    "USE mycatalog.myschema",
    r#"(UseStatement
  (KeywordUse "USE")
  (DotExpression
    (Whitespace " ")
    (Identifier "mycatalog")
    (Dot ".")
    (Identifier "myschema")))"#
  );
}

/// Trino `CALL system.runtime.kill_query('id')`: invoke a system procedure via dotted path
#[test]
fn trino__call__system_procedure__should_parse() {
  assert_tree!(
    TrinoDialect,
    "CALL system.runtime.kill_query('id')",
    r#"(CallStatement
  (KeywordCall "CALL")
  (DotExpression
    (Whitespace " ")
    (Identifier "system")
    (Dot ".")
    (Identifier "runtime")
    (Dot ".")
    (Identifier "kill_query"))
  (LParen "(")
  (StringLiteral
    (String "'id'"))
  (RParen ")"))"#
  );
}
