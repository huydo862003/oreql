use std::sync::LazyLock;

use crate::OreqlSyntaxKind;
use crate::base_dialect::DialectParserConfig;
use crate::dialects::DuckdbDialect;
use crate::types::{
  InfixOperator, PostfixOperator, PrefixOperator, SyntaxDispatchEntry, SyntaxKindMap, SyntaxKindSet,
};

pub static DUCKDB_PARSER_CONFIG: LazyLock<DialectParserConfig<DuckdbDialect>> =
  LazyLock::new(|| {
    let base = DialectParserConfig::<DuckdbDialect>::default();
    DialectParserConfig::builder()
      // Extend infix operators: add %, DStar (**), DSlash (//), DPipe (||), DLt (<<), DGt (>>), AT TIME ZONE
      .with_infix_operators(base.infix_operators.extend(&[
        (
          &[OreqlSyntaxKind::Percent],
          InfixOperator::left(90),
        ),
        (
          &[OreqlSyntaxKind::DStar],
          InfixOperator::left(95),
        ),
        (
          &[OreqlSyntaxKind::DSlash],
          InfixOperator::left(90),
        ),
        (
          &[OreqlSyntaxKind::DPipe],
          InfixOperator::left(80),
        ),
        (
          &[OreqlSyntaxKind::DLt],
          InfixOperator::left(75),
        ),
        (
          &[OreqlSyntaxKind::DGt],
          InfixOperator::left(75),
        ),
        (
          &[
            OreqlSyntaxKind::KeywordAt,
            OreqlSyntaxKind::KeywordTime,
            OreqlSyntaxKind::KeywordZone,
          ],
          InfixOperator::handler(90, super::handlers::parse_at_time_zone),
        ),
      ]))
      // Override postfix operators to add slice support for LBracket
      .with_postfix_operator_precedence({
        let map: SyntaxKindMap<PostfixOperator> = [
          (
            OreqlSyntaxKind::Arrow,
            PostfixOperator::new(10),
          ),
          (
            OreqlSyntaxKind::FatArrow,
            PostfixOperator::new(10),
          ),
          (
            OreqlSyntaxKind::LParen,
            PostfixOperator::new(100),
          ),
          (
            OreqlSyntaxKind::LBracket,
            PostfixOperator {
              precedence: 100,
              parse_fn: Some(super::handlers::parse_subscript_or_slice),
            },
          ),
        ]
        .into_iter()
        .collect();
        map
      })
      // Add DuckDB-specific expression prefix atoms
      .with_expression_prefix_atoms(base.expression_prefix_atoms.extend(&[
        (
          &[OreqlSyntaxKind::LBracket],
          PrefixOperator::handler(
            0,
            super::handlers::parse_list_expression,
          ),
        ),
        (
          &[OreqlSyntaxKind::LBrace],
          PrefixOperator::handler(0, super::handlers::parse_struct_literal),
        ),
        (
          &[OreqlSyntaxKind::Variable],
          PrefixOperator::handler(
            0,
            super::handlers::parse_variable_placeholder,
          ),
        ),
      ]))
      // Extend SELECT post-FROM clauses with USING SAMPLE, TABLESAMPLE
      .with_select_post_from_clauses(base.select_post_from_clauses.extend(&[
        (
          &[
            OreqlSyntaxKind::KeywordUsing,
            OreqlSyntaxKind::KeywordSample,
          ],
          SyntaxDispatchEntry::handler(5, |context| {
            super::handlers::parse_using_sample_clause(context)
          }),
        ),
        (
          &[OreqlSyntaxKind::KeywordTablesample],
          SyntaxDispatchEntry::handler(5, |context| {
            super::handlers::parse_tablesample_clause(context)
          }),
        ),
      ]))
      // Add DuckDB statements: ATTACH, DETACH, INSTALL, PIVOT, UNPIVOT
      .with_statements(base.statements.extend(&[
        (
          &[OreqlSyntaxKind::KeywordAttach],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_attach_statement(context)
          }),
        ),
        (
          &[OreqlSyntaxKind::KeywordDetach],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_detach_statement(context)
          }),
        ),
        (
          &[OreqlSyntaxKind::KeywordInstall],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_install_statement(context)
          }),
        ),
        (
          &[OreqlSyntaxKind::KeywordLoad],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_load_extension_statement(context)
          }),
        ),
        (
          &[OreqlSyntaxKind::KeywordCopy],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_copy_statement(context)
          }),
        ),
        (
          &[OreqlSyntaxKind::KeywordPivot],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_pivot_statement(context)
          }),
        ),
        (
          &[OreqlSyntaxKind::KeywordUnpivot],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_unpivot_statement(context)
          }),
        ),
        (
          &[OreqlSyntaxKind::KeywordCheckpoint],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_checkpoint_statement(context)
          }),
        ),
        (
          &[OreqlSyntaxKind::KeywordReset],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_reset_statement(context)
          }),
        ),
        (
          &[
            OreqlSyntaxKind::KeywordExport,
            OreqlSyntaxKind::KeywordDatabase,
          ],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_export_database_statement(context)
          }),
        ),
        (
          &[
            OreqlSyntaxKind::KeywordImport,
            OreqlSyntaxKind::KeywordDatabase,
          ],
          SyntaxDispatchEntry::handler(1, |context| {
            super::handlers::parse_import_database_statement(context)
          }),
        ),
      ]))
      // Add MACRO to creatable objects
      .with_creatable_objects(base.creatable_objects.extend(&[(
        &[OreqlSyntaxKind::KeywordMacro],
        SyntaxDispatchEntry::handler(1, |context| {
          super::handlers::parse_create_macro(context)
        }),
      )]))
      // Allow OR REPLACE on views and tables
      .with_create_view_prefix_modifiers(
        base.create_view_prefix_modifiers.extend(&[(
          &[OreqlSyntaxKind::KeywordOr, OreqlSyntaxKind::KeywordReplace],
          SyntaxDispatchEntry::keyword(1),
        )]),
      )
      // Add POSITIONAL as a valid join kind
      .with_join_kind_keywords({
        let mut set: SyntaxKindSet = base.join_kind_keywords.iter().collect();
        set.insert(OreqlSyntaxKind::KeywordPositional);
        set
      })
      .build()
  });
