use super::*;

/// BigQuery DROP PROCEDURE [IF EXISTS] p
#[test]
fn bigquery__drop_procedure__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "DROP PROCEDURE IF EXISTS p",
    r#"(DropProcedureStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "p"))"#
  );
}

/// BigQuery CREATE PROCEDURE with IN parameter
#[test]
fn bigquery__create_procedure__in_param__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "CREATE PROCEDURE p(IN x INT64) BEGIN SELECT 1; END",
    r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "p")
  (LParen "(")
  (ColumnDefinition
    (KeywordIn "IN")
    (Whitespace " ")
    (Identifier "x")
    (DataType
      (Whitespace " ")
      (KeywordInt64 "INT64")))
  (RParen ")")
  (Whitespace " ")
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordSelect "SELECT")
  (Whitespace " ")
  (Number "1")
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

/// BigQuery CREATE OR REPLACE PROCEDURE with OUT and INOUT parameters
#[test]
fn bigquery__create_procedure__out_inout_params__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "CREATE OR REPLACE PROCEDURE p(IN x INT64, OUT y INT64, INOUT z INT64) BEGIN SELECT 1; END",
    r#"(CreateProcedureStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordProcedure "PROCEDURE")
  (Whitespace " ")
  (Identifier "p")
  (LParen "(")
  (ColumnDefinition
    (KeywordIn "IN")
    (Whitespace " ")
    (Identifier "x")
    (DataType
      (Whitespace " ")
      (KeywordInt64 "INT64")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (KeywordOut "OUT")
    (Whitespace " ")
    (Identifier "y")
    (DataType
      (Whitespace " ")
      (KeywordInt64 "INT64")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (KeywordInout "INOUT")
    (Whitespace " ")
    (Identifier "z")
    (DataType
      (Whitespace " ")
      (KeywordInt64 "INT64")))
  (RParen ")")
  (Whitespace " ")
  (KeywordBegin "BEGIN")
  (Whitespace " ")
  (KeywordSelect "SELECT")
  (Whitespace " ")
  (Number "1")
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}
