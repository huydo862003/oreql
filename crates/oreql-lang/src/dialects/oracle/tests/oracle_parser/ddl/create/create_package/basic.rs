use super::*;

#[test]
fn oracle__create_package__basic__should_parse() {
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
    (Semicolon ";"))
  (Whitespace " ")
  (KeywordEnd "END")
  (Whitespace " ")
  (Identifier "pkg_emp")
  (Semicolon ";"))"#
  );
}
