use super::*;

/// CREATE VIRTUAL TABLE with module name and no argument list
#[test]
fn sqlite__create_virtual_table_statement__with_module_name_only__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE VIRTUAL TABLE t USING module_name",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordVirtual "VIRTUAL")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (UsingProperty
    (Whitespace " ")
    (KeywordUsing "USING")
    (Whitespace " ")
    (Identifier "module_name")))"#
  );
}

/// CREATE VIRTUAL TABLE with module argument list
#[test]
fn sqlite__create_virtual_table_statement__with_module_argument_list__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE VIRTUAL TABLE t USING fts5(content)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordVirtual "VIRTUAL")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (UsingProperty
    (Whitespace " ")
    (KeywordUsing "USING")
    (Whitespace " ")
    (Identifier "fts5"))
  (ErrorNode
    (LParen "(")
    (Identifier "content")
    (RParen ")")))"#
  );
}

/// CREATE VIRTUAL TABLE IF NOT EXISTS with module arguments
#[test]
fn sqlite__create_virtual_table_statement__with_if_not_exists_guard_and_module_arguments__should_parse()
 {
  assert_tree!(
    SqliteDialect,
    "CREATE VIRTUAL TABLE IF NOT EXISTS t USING fts5(content, tokenize='porter')",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordVirtual "VIRTUAL")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (UsingProperty
    (Whitespace " ")
    (KeywordUsing "USING")
    (Whitespace " ")
    (Identifier "fts5"))
  (ErrorNode
    (LParen "(")
    (Identifier "content")
    (Comma ",")
    (Whitespace " ")
    (Identifier "tokenize")
    (Eq "=")
    (String "'porter'")
    (RParen ")")))"#
  );
}
