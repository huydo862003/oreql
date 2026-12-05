use crate::base_dialect::DialectParser;
use crate::base_dialect::context::ParserContext;
use crate::tests::utils::TestBaseDialect;
use crate::types::{AstNode, MergeStatement, OreqlDiagnosticKind, OreqlStringPool};
use crate::{OreqlDiagnostic, OreqlSyntaxTree, assert_tree};

fn parse_merge(sql: &str) -> (OreqlSyntaxTree, Vec<OreqlDiagnostic>) {
  let pool = OreqlStringPool::new(sql);
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  (ctx.builder.finish(), ctx.diagnostics)
}

#[test]
fn merge_tree_snapshot() {
  assert_tree!(
    "MERGE INTO t USING s ON t.id = s.id WHEN MATCHED THEN DELETE",
    r#"(MergeStatement
  (KeywordMerge "MERGE")
  (Whitespace " ")
  (KeywordInto "INTO")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordUsing "USING")
  (TableReference
    (Whitespace " ")
    (Identifier "s"))
  (JoinOnClause
    (Whitespace " ")
    (KeywordOn "ON")
    (BinaryExpression
      (DotExpression
        (ColumnReference
          (Whitespace " ")
          (Identifier "t"))
        (Dot ".")
        (Identifier "id"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (DotExpression
        (ColumnReference
          (Whitespace " ")
          (Identifier "s"))
        (Dot ".")
        (Identifier "id"))))
  (MergeWhenClause
    (Whitespace " ")
    (KeywordWhen "WHEN")
    (Whitespace " ")
    (KeywordMatched "MATCHED")
    (Whitespace " ")
    (KeywordThen "THEN")
    (Whitespace " ")
    (KeywordDelete "DELETE")))"#
  );
}

#[test]
fn merge_full_multi_branch_with_returning() {
  let (tree, diagnostics) = parse_merge(
    "MERGE INTO target AS t USING source AS s ON t.id = s.id WHEN MATCHED AND s.deleted = true THEN DELETE WHEN MATCHED THEN UPDATE SET t.val = s.val WHEN NOT MATCHED THEN INSERT (id, val) VALUES (s.id, s.val) RETURNING t.id",
  );
  assert!(
    diagnostics.is_empty(),
    "diagnostics: {diagnostics:?}"
  );
  let statement = MergeStatement::cast(tree.root()).unwrap();
  assert!(statement.target().is_some());
  assert!(statement.source().is_some());
  assert!(statement.on_clause().unwrap().condition().is_some());
  let branches: Vec<_> = statement.when_clauses().collect();
  assert_eq!(branches.len(), 3);
  assert!(branches[0].negated().is_none());
  assert!(branches[0].condition().is_some());
  assert!(branches[0].action().is_some());
  assert!(branches[1].set_clause().is_some());
  assert!(branches[1].action().is_some());
  assert!(branches[2].negated().is_some());
  assert_eq!(branches[2].columns().count(), 2);
  assert!(branches[2].values_clause().is_some());
  assert!(branches[2].action().is_some());
  assert_eq!(
    statement.returning_clause().unwrap().expressions().count(),
    1
  );
}

#[test]
fn merge_subquery_source_and_by_source_target_do_nothing() {
  let (tree, diagnostics) = parse_merge(
    "MERGE target USING (SELECT id, val FROM staging) AS s ON target.id = s.id WHEN NOT MATCHED BY SOURCE THEN DELETE WHEN NOT MATCHED BY TARGET THEN INSERT DEFAULT VALUES WHEN MATCHED THEN DO NOTHING",
  );
  assert!(
    diagnostics.is_empty(),
    "diagnostics: {diagnostics:?}"
  );
  let statement = MergeStatement::cast(tree.root()).unwrap();
  assert!(statement.target().is_some());
  assert!(statement.source().is_some());
  let branches: Vec<_> = statement.when_clauses().collect();
  assert_eq!(branches.len(), 3);
  assert!(branches[0].negated().is_some());
  assert!(branches[0].match_target().is_some());
  assert!(branches[0].action().is_some());
  assert!(branches[1].negated().is_some());
  assert!(branches[1].match_target().is_some());
  assert!(branches[1].values_clause().is_some());
  assert!(branches[2].negated().is_none());
  assert!(branches[2].action().is_some());
}

#[test]
fn merge_with_cte() {
  let (tree, diagnostics) = parse_merge(
    "WITH src AS (SELECT 1 AS id) MERGE INTO target t USING src s ON t.id = s.id WHEN MATCHED THEN DELETE",
  );
  assert!(
    diagnostics.is_empty(),
    "diagnostics: {diagnostics:?}"
  );
  let statement = MergeStatement::cast(tree.root()).unwrap();
  assert_eq!(
    statement.with_clause().unwrap().ctes().count(),
    1
  );
  assert!(statement.target().is_some());
  assert!(statement.source().is_some());
  assert_eq!(statement.when_clauses().count(), 1);
}

#[test]
fn merge_missing_on_emits_diagnostic() {
  let (_tree, diagnostics) = parse_merge("MERGE INTO target USING source WHEN MATCHED THEN DELETE");
  assert_eq!(
    diagnostics.len(),
    1,
    "diagnostics: {diagnostics:?}"
  );
  assert_eq!(
    diagnostics[0].kind,
    OreqlDiagnosticKind::ExpectedToken { expected: "ON" }
  );
  assert_eq!(
    diagnostics[0].range.start_byte_offset,
    31
  );
  assert_eq!(diagnostics[0].range.end_byte_offset, 35);
}

#[test]
fn merge_sql_server_output_clause() {
  let (tree, diagnostics) = parse_merge(
    "MERGE INTO target t USING source s ON t.id = s.id WHEN MATCHED THEN DELETE OUTPUT DELETED.id",
  );
  assert!(
    diagnostics.is_empty(),
    "diagnostics: {diagnostics:?}"
  );
  let statement = MergeStatement::cast(tree.root()).unwrap();
  assert_eq!(
    statement.output_clause().unwrap().expressions().count(),
    1
  );
}

#[test]
fn merge_into_only_modifier_parses_without_errors() {
  let (_, diagnostics) =
    parse_merge("MERGE INTO ONLY t USING s ON t.id = s.id WHEN MATCHED THEN DELETE");
  assert!(
    diagnostics.is_empty(),
    "{diagnostics:?}"
  );
}

#[test]
fn merge_invalid_by_target_reports_expected_one_of() {
  let (_, diagnostics) =
    parse_merge("MERGE INTO t USING s ON t.id = s.id WHEN MATCHED BY x THEN DELETE");
  assert!(
    diagnostics.iter().any(|diagnostic| matches!(
      diagnostic.kind,
      OreqlDiagnosticKind::ExpectedOneOf { .. }
    )),
    "{diagnostics:?}"
  );
}
