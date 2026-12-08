use super::*;

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::{
  AstNode, BinaryExpression, InsertStatement, OreqlDiagnosticKind, OreqlStringPool,
  OreqlSyntaxKind, TupleExpression,
};
use crate::{OreqlDiagnostic, OreqlSyntaxTree};

fn parse_insert(sql: &str) -> (OreqlSyntaxTree, Vec<OreqlDiagnostic>) {
  let pool = OreqlStringPool::new(sql);
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  (ctx.builder.finish(), ctx.diagnostics)
}

#[test]
fn insert_values_tree_snapshot() {
  assert_tree!(
    "INSERT INTO users (id, name) VALUES (1, 'alice')",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (TableReference
      (Whitespace " ")
      (Identifier "users"))
    (Whitespace " ")
    (LParen "(")
    (ColumnReference
      (Identifier "id"))
    (Comma ",")
    (ColumnReference
      (Whitespace " ")
      (Identifier "name"))
    (RParen ")"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (Comma ",")
      (StringLiteral
        (Whitespace " ")
        (String "'alice'"))
      (RParen ")"))))"#
  );
}

#[test]
fn insert_values_with_columns_and_multiple_rows() {
  let (tree, diagnostics) =
    parse_insert("INSERT INTO users (id, name) VALUES (1, 'alice'), (2, DEFAULT)");
  assert!(
    diagnostics.is_empty(),
    "diagnostics: {diagnostics:?}"
  );
  let statement = InsertStatement::cast(tree.root()).unwrap();
  assert!(statement.with_clause().is_none());
  let into = statement.into_clause().unwrap();
  assert_eq!(
    into.table().unwrap().syntax().kind(),
    OreqlSyntaxKind::TableReference
  );
  assert_eq!(into.columns().count(), 2);
  let values = statement.values_clause().unwrap();
  let rows: Vec<_> = values.rows().collect();
  assert_eq!(rows.len(), 2);
  let first_tuple = TupleExpression::cast(rows[0].syntax()).unwrap();
  assert_eq!(first_tuple.items().count(), 2);
  let second_tuple = TupleExpression::cast(rows[1].syntax()).unwrap();
  assert_eq!(second_tuple.items().count(), 2);
}

#[test]
fn insert_default_values() {
  let (tree, diagnostics) = parse_insert("INSERT INTO logs DEFAULT VALUES");
  assert!(
    diagnostics.is_empty(),
    "diagnostics: {diagnostics:?}"
  );
  let statement = InsertStatement::cast(tree.root()).unwrap();
  assert!(statement.into_clause().unwrap().table().is_some());
  assert!(statement.values_clause().is_some());
}

#[test]
fn insert_select_and_parenthesized_union() {
  let (tree, diagnostics) =
    parse_insert("INSERT INTO archive (id, name) SELECT id, name FROM users WHERE active = true");
  assert!(
    diagnostics.is_empty(),
    "diagnostics: {diagnostics:?}"
  );
  let statement = InsertStatement::cast(tree.root()).unwrap();
  assert_eq!(
    statement.into_clause().unwrap().columns().count(),
    2
  );
  assert!(statement.query().is_some());

  let (tree, diagnostics) = parse_insert("INSERT INTO nums (SELECT 1 UNION SELECT 2)");
  assert!(
    diagnostics.is_empty(),
    "diagnostics: {diagnostics:?}"
  );
  let statement = InsertStatement::cast(tree.root()).unwrap();
  assert_eq!(
    statement.into_clause().unwrap().columns().count(),
    0
  );
  assert!(statement.query().is_some());
}

#[test]
fn insert_mysql_set_and_on_duplicate_key() {
  let (tree, diagnostics) = parse_insert("INSERT INTO users SET id = 1, name = 'alice'");
  assert!(
    diagnostics.is_empty(),
    "diagnostics: {diagnostics:?}"
  );
  let statement = InsertStatement::cast(tree.root()).unwrap();
  assert_eq!(
    statement.set_clause().unwrap().assignments().count(),
    2
  );

  let (tree, diagnostics) = parse_insert(
    "INSERT INTO users (id, name) VALUES (1, 'alice') ON DUPLICATE KEY UPDATE name = 'bob', id = 2",
  );
  assert!(
    diagnostics.is_empty(),
    "diagnostics: {diagnostics:?}"
  );
  let statement = InsertStatement::cast(tree.root()).unwrap();
  let on_dup = statement.on_duplicate_key_clause().unwrap();
  assert_eq!(
    on_dup.set_clause().unwrap().assignments().count(),
    2
  );
}

#[test]
fn insert_with_cte() {
  let (tree, diagnostics) = parse_insert(
    "WITH src AS (SELECT 1 AS id, 'alice' AS name) INSERT INTO users SELECT id, name FROM src RETURNING *",
  );
  assert!(
    diagnostics.is_empty(),
    "diagnostics: {diagnostics:?}"
  );
  let statement = InsertStatement::cast(tree.root()).unwrap();
  assert_eq!(
    statement.with_clause().unwrap().ctes().count(),
    1
  );
  assert!(statement.into_clause().is_some());
  assert!(statement.query().is_some());
  assert!(statement.returning_clause().is_some());
}

#[test]
fn insert_missing_body_emits_diagnostic() {
  let (_tree, diagnostics) = parse_insert("INSERT INTO users");
  assert_eq!(
    diagnostics.len(),
    1,
    "diagnostics: {diagnostics:?}"
  );
  assert_eq!(
    diagnostics[0].kind,
    OreqlDiagnosticKind::ExpectedOneOf {
      expected: "VALUES, SELECT, or SET",
    }
  );

  // Malformed `INSERT OR INTO` must not swallow `INTO` as a conflict action
  let (_tree, diagnostics) = parse_insert("INSERT OR INTO users VALUES (1)");
  assert_eq!(
    diagnostics.len(),
    1,
    "diagnostics: {diagnostics:?}"
  );
  assert_eq!(
    diagnostics[0].kind,
    OreqlDiagnosticKind::ExpectedOneOf {
      expected: "REPLACE, IGNORE, ABORT, FAIL, or ROLLBACK",
    }
  );
  assert_eq!(
    diagnostics[0].range.start_byte_offset,
    10
  );
  assert_eq!(diagnostics[0].range.end_byte_offset, 14);
}

#[test]
fn insert_mysql_set_assignment_expressions() {
  let (tree, diagnostics) = parse_insert("INSERT INTO users SET id = 1, name = 'alice'");
  assert!(
    diagnostics.is_empty(),
    "diagnostics: {diagnostics:?}"
  );
  let statement = InsertStatement::cast(tree.root()).unwrap();
  let assignments: Vec<_> = statement.set_clause().unwrap().assignments().collect();
  assert_eq!(assignments.len(), 2);
  for assignment in assignments {
    let binary = BinaryExpression::cast(assignment.syntax()).unwrap();
    assert!(binary.left().is_some());
    assert!(binary.operator().is_some());
    assert!(binary.right().is_some());
  }
}
