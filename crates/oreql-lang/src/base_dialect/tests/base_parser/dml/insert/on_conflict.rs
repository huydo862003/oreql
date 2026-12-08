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
fn insert_on_conflict_and_returning() {
  let (tree, diagnostics) = parse_insert(
    "INSERT INTO users AS u (id, name) VALUES (1, 'alice') ON CONFLICT (id) WHERE id > 0 DO UPDATE SET name = excluded.name WHERE u.id > 0 RETURNING id, name AS user_name",
  );
  assert!(
    diagnostics.is_empty(),
    "diagnostics: {diagnostics:?}"
  );
  let statement = InsertStatement::cast(tree.root()).unwrap();
  let on_conflict = statement.on_conflict_clause().unwrap();
  assert_eq!(on_conflict.columns().count(), 1);
  assert!(on_conflict.action().is_some());
  assert_eq!(
    on_conflict.set_clause().unwrap().assignments().count(),
    1
  );
  assert_eq!(on_conflict.where_clauses().count(), 2);
  let returning = statement.returning_clause().unwrap();
  assert_eq!(returning.expressions().count(), 2);

  let (tree, diagnostics) =
    parse_insert("INSERT INTO users (id) VALUES (1) ON CONFLICT ON CONSTRAINT pk_users DO NOTHING");
  assert!(
    diagnostics.is_empty(),
    "diagnostics: {diagnostics:?}"
  );
  let statement = InsertStatement::cast(tree.root()).unwrap();
  let on_conflict = statement.on_conflict_clause().unwrap();
  assert!(on_conflict.constraint_name().unwrap().name().is_some());
  assert!(on_conflict.action().is_some());
  assert!(on_conflict.set_clause().is_none());
}
