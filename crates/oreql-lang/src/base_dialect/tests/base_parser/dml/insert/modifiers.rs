use super::*;

use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::types::{AstNode, InsertStatement, OreqlStringPool};
use crate::{OreqlDiagnostic, OreqlSyntaxTree};

fn parse_insert(sql: &str) -> (OreqlSyntaxTree, Vec<OreqlDiagnostic>) {
  let pool = OreqlStringPool::new(sql);
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  (ctx.builder.finish(), ctx.diagnostics)
}

#[test]
fn insert_modifiers() {
  for sql in [
    "INSERT IGNORE INTO t VALUES (1)",
    "INSERT OR REPLACE INTO t VALUES (1)",
    "INSERT OR IGNORE INTO t VALUES (1)",
    "INSERT OR ABORT INTO t VALUES (1)",
    "INSERT OVERWRITE TABLE t SELECT 1",
    "INSERT t (a) VALUES (1)",
  ] {
    let (tree, diagnostics) = parse_insert(sql);
    assert!(
      diagnostics.is_empty(),
      "{sql}: {diagnostics:?}"
    );
    assert!(
      InsertStatement::cast(tree.root()).is_some(),
      "{sql}"
    );
  }
}

#[test]
fn insert_replace_into_overriding_and_output() {
  // MySQL / SQLite `REPLACE INTO` routes to `InsertStatement`
  let (tree, diagnostics) = parse_insert("REPLACE INTO users (id, name) VALUES (1, 'alice')");
  assert!(
    diagnostics.is_empty(),
    "diagnostics: {diagnostics:?}"
  );
  let statement = InsertStatement::cast(tree.root()).unwrap();
  assert_eq!(
    statement.into_clause().unwrap().columns().count(),
    2
  );
  assert!(statement.values_clause().is_some());

  // PostgreSQL `OVERRIDING SYSTEM|USER VALUE`
  let (tree, diagnostics) =
    parse_insert("INSERT INTO users (id) OVERRIDING SYSTEM VALUE VALUES (1)");
  assert!(
    diagnostics.is_empty(),
    "diagnostics: {diagnostics:?}"
  );
  let statement = InsertStatement::cast(tree.root()).unwrap();
  assert!(statement.values_clause().is_some());

  // SQL Server `OUTPUT INSERTED.* INTO audit (id)`
  let (tree, diagnostics) =
    parse_insert("INSERT INTO users (id) OUTPUT INSERTED.id INTO audit (id) VALUES (1)");
  assert!(
    diagnostics.is_empty(),
    "diagnostics: {diagnostics:?}"
  );
  let statement = InsertStatement::cast(tree.root()).unwrap();
  let output = statement.output_clause().unwrap();
  assert_eq!(output.expressions().count(), 1);
  assert_eq!(
    output.into_clause().unwrap().columns().count(),
    1
  );
  assert!(statement.values_clause().is_some());
}
