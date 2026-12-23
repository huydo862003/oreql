use super::*;

#[test]
fn oracle__create_package_body__basic__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE PACKAGE BODY pkg_emp AS PROCEDURE hire(id NUMBER) IS BEGIN NULL; END hire; END pkg_emp;",
    r#"(CreatePackageStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordPackage "PACKAGE")
  (Whitespace " ")
  (KeywordBody "BODY")
  (Whitespace " ")
  (Identifier "pkg_emp")
  (Whitespace " ")
  (KeywordAs "AS")
  (CreateProcedureStatement
    (Whitespace " ")
    (KeywordProcedure "PROCEDURE")
    (Whitespace " ")
    (Identifier "hire")
    (LParen "(")
    (ColumnDefinition
      (Identifier "id")
      (DataType
        (Whitespace " ")
        (KeywordNumber "NUMBER")))
    (RParen ")")
    (Whitespace " ")
    (KeywordIs "IS")
    (Whitespace " ")
    (KeywordBegin "BEGIN")
    (Whitespace " ")
    (KeywordNull "NULL")
    (Semicolon ";")
    (Whitespace " ")
    (KeywordEnd "END")
    (Whitespace " ")
    (Identifier "hire")
    (Semicolon ";"))
  (Whitespace " ")
  (KeywordEnd "END")
  (Whitespace " ")
  (Identifier "pkg_emp")
  (Semicolon ";"))"#
  );
}
