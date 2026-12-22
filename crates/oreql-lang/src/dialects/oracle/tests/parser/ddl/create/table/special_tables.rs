use super::*;

/// Oracle `CREATE TABLE t OF type OBJECT IDENTIFIER IS PRIMARY KEY` (object table OID)
#[test]
fn oracle__create_table__object_identifier__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t OF emp_type OBJECT IDENTIFIER IS PRIMARY KEY",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (TableOfClause
    (Whitespace " ")
    (KeywordOf "OF")
    (Whitespace " ")
    (Identifier "emp_type"))
  (OracleObjectIdentifierClause
    (Whitespace " ")
    (KeywordObject "OBJECT")
    (Whitespace " ")
    (Identifier "IDENTIFIER")
    (Whitespace " ")
    (KeywordIs "IS")
    (Whitespace " ")
    (KeywordPrimaryKey "PRIMARY KEY")))"#
  );
}

/// Oracle `NESTED TABLE nested_col STORE AS nt_name` after column list
#[test]
fn oracle__create_table__nested_table__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (nested_col dep_type) NESTED TABLE nested_col STORE AS nt_name",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "nested_col")
    (DataType
      (Whitespace " ")
      (Identifier "dep_type")))
  (RParen ")")
  (OracleNestedTableProperty
    (Whitespace " ")
    (KeywordNested "NESTED")
    (Whitespace " ")
    (KeywordTable "TABLE")
    (Whitespace " ")
    (Identifier "nested_col")
    (Whitespace " ")
    (Identifier "STORE")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (Identifier "nt_name")))"#
  );
}

/// Oracle `XMLTYPE col STORE AS CLOB` XMLType storage clause
#[test]
fn oracle__create_table__xmltype_store_as() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (col XMLTYPE) XMLTYPE col STORE AS CLOB",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "col")
    (DataType
      (Whitespace " ")
      (KeywordXmltype "XMLTYPE")))
  (RParen ")")
  (OracleXmltypeStorageProperty
    (Whitespace " ")
    (KeywordXmltype "XMLTYPE")
    (Whitespace " ")
    (Identifier "col")
    (Whitespace " ")
    (Identifier "STORE")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (KeywordClob "CLOB")))"#
  );
}

/// Oracle CREATE TABLE OF type_name (object table, TableOfClause)
#[test]
fn oracle__create_table__of_type__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t OF employee_type",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (TableOfClause
    (Whitespace " ")
    (KeywordOf "OF")
    (Whitespace " ")
    (Identifier "employee_type")))"#
  );
}

/// Oracle `CREATE TABLE xml_t OF XMLTYPE` object table on XMLTYPE
///
/// Parses correctly - `TableOfClause` node is produced with XMLTYPE identifier
#[test]
fn oracle__create_table__of_xmltype__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE xml_t OF XMLTYPE",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "xml_t")
  (TableOfClause
    (Whitespace " ")
    (KeywordOf "OF")
    (Whitespace " ")
    (KeywordXmltype "XMLTYPE")))"#
  );
}

/// Oracle CREATE TABLE with PERIOD FOR SYSTEM_TIME (temporal table)
#[test]
fn oracle__create_table__period_for_system_time__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE TABLE t (id NUMBER, col_start DATE, col_end DATE, PERIOD FOR SYSTEM_TIME (col_start, col_end))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordNumber "NUMBER")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "col_start")
    (DataType
      (Whitespace " ")
      (KeywordDate "DATE")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "col_end")
    (DataType
      (Whitespace " ")
      (KeywordDate "DATE")))
  (Comma ",")
  (PeriodForSystemTimeClause
    (Whitespace " ")
    (KeywordPeriod "PERIOD")
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (KeywordSystemTime "SYSTEM_TIME")
    (Whitespace " ")
    (LParen "(")
    (Identifier "col_start")
    (Comma ",")
    (Whitespace " ")
    (Identifier "col_end")
    (RParen ")"))
  (RParen ")"))"#
  );
}
