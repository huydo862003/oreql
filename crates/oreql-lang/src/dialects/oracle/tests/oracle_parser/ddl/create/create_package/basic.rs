use super::*;

#[test]
fn oracle__create_package__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE OR REPLACE PACKAGE pkg_emp AS PROCEDURE hire(id NUMBER); END pkg_emp;",
    r#"(CreatePackageStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordPackage "PACKAGE")
  (TableReference
    (Whitespace " ")
    (Identifier "pkg_emp"))
  (Whitespace " ")
  (KeywordAs "AS")
  (CreateProcedureStatement
    (Whitespace " ")
    (KeywordProcedure "PROCEDURE")
    (FunctionReference
      (Whitespace " ")
      (Identifier "hire"))
    (LParen "(")
    (ColumnDefinition
      (Identifier "id")
      (DataType
        (Whitespace " ")
        (KeywordDecimal "NUMBER")))
    (RParen ")")
    (Semicolon ";"))
  (Whitespace " ")
  (KeywordEnd "END")
  (Whitespace " ")
  (Identifier "pkg_emp")
  (Semicolon ";"))"#
  );
}
