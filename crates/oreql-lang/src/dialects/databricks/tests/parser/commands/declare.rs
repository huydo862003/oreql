use super::*;

/// Databricks DECLARE VARIABLE
#[test]
fn databricks__commands__declare_variable__basic__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "DECLARE VARIABLE v INT DEFAULT 42",
    r#"(DeclareVariableStatement
  (KeywordDeclare "DECLARE")
  (Whitespace " ")
  (KeywordVariable "VARIABLE")
  (Whitespace " ")
  (Identifier "v")
  (DataType
    (Whitespace " ")
    (KeywordInt "INT"))
  (Whitespace " ")
  (KeywordDefault "DEFAULT")
  (NumberLiteral
    (Whitespace " ")
    (Number "42")))"#
  );
}

/// Databricks DECLARE OR REPLACE VARIABLE with type
#[test]
fn databricks__commands__declare_variable__or_replace__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "DECLARE OR REPLACE VARIABLE v STRING",
    r#"(DeclareVariableStatement
  (KeywordDeclare "DECLARE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordVariable "VARIABLE")
  (Whitespace " ")
  (Identifier "v")
  (DataType
    (Whitespace " ")
    (KeywordString "STRING")))"#
  );
}
