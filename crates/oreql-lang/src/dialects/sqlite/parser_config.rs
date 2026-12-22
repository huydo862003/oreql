use std::sync::LazyLock;

use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, DialectParserConfig};
use crate::dialects::SqliteDialect;
use crate::types::{
  DispatchTable, InfixOperator, PostfixOperator, SyntaxDispatchEntry, SyntaxDispatchTable,
  SyntaxKindMap,
};

pub static SQLITE_PARSER_CONFIG: LazyLock<DialectParserConfig<SqliteDialect>> =
  LazyLock::new(|| {
    DialectParserConfig::builder()
      // Infix operators
      // All base operators plus SQLite-specific: DPipe (||), Percent (%), MATCH (infix)
      .with_infix_operators(DispatchTable::from_entries(&[
        // Symbol operators (same as base)
        (&[ColonEq], InfixOperator::right(10)),
        (&[KeywordOr], InfixOperator::left(20)),
        (&[KeywordAnd], InfixOperator::left(30)),
        (&[Eq], InfixOperator::left(40)),
        (&[DEq], InfixOperator::left(40)),
        (&[Neq], InfixOperator::left(40)),
        (&[LtGt], InfixOperator::left(40)),
        (&[NullSafeEq], InfixOperator::left(40)),
        (&[Gt], InfixOperator::left(60)),
        (&[Gte], InfixOperator::left(60)),
        (&[Lt], InfixOperator::left(60)),
        (&[Lte], InfixOperator::left(60)),
        (&[Amp], InfixOperator::left(70)),
        (&[Caret], InfixOperator::left(70)),
        (&[Pipe], InfixOperator::left(70)),
        // SQLite: || is string concatenation
        (&[DPipe], InfixOperator::left(80)),
        (&[Minus], InfixOperator::left(80)),
        (&[Plus], InfixOperator::left(80)),
        (&[KeywordMod], InfixOperator::left(80)),
        // SQLite: % is modulo
        (&[Percent], InfixOperator::left(80)),
        (
          &[KeywordCollate],
          InfixOperator::left(95),
        ),
        (&[KeywordDiv], InfixOperator::left(90)),
        (&[LRArrow], InfixOperator::left(90)),
        (&[Slash], InfixOperator::left(90)),
        (&[Star], InfixOperator::left(90)),
        (
          &[Dot],
          InfixOperator::handler(130, |context, config| {
            context.parse_dot_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[DotColon],
          InfixOperator::handler(120, |context, config| {
            context.parse_type_cast_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[DColon],
          InfixOperator::handler(120, |context, config| {
            context.parse_type_cast_expression::<SqliteDialect>(config)
          }),
        ),
        // Keyword infix operators
        (
          &[KeywordBetween],
          InfixOperator::handler(50, |context, config| {
            context.parse_between_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordNot, KeywordBetween],
          InfixOperator::handler(50, |context, config| {
            context.parse_between_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordIn],
          InfixOperator::handler(50, |context, config| {
            context.parse_in_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordNot, KeywordIn],
          InfixOperator::handler(50, |context, config| {
            context.parse_in_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordLike],
          InfixOperator::handler(50, |context, config| {
            context.parse_like_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordNot, KeywordLike],
          InfixOperator::handler(50, |context, config| {
            context.parse_like_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordIlike],
          InfixOperator::handler(50, |context, config| {
            context.parse_ilike_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordNot, KeywordIlike],
          InfixOperator::handler(50, |context, config| {
            context.parse_ilike_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordRlike],
          InfixOperator::handler(50, |context, config| {
            context.parse_rlike_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordRegexp],
          InfixOperator::handler(50, |context, config| {
            context.parse_rlike_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordNot, KeywordRlike],
          InfixOperator::handler(50, |context, config| {
            context.parse_rlike_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordNot, KeywordRegexp],
          InfixOperator::handler(50, |context, config| {
            context.parse_rlike_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordGlob],
          InfixOperator::handler(50, |context, config| {
            context.parse_glob_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordNot, KeywordGlob],
          InfixOperator::handler(50, |context, config| {
            context.parse_glob_expression::<SqliteDialect>(config)
          }),
        ),
        // SQLite: MATCH is an infix operator (FTS)
        (
          &[KeywordMatch],
          InfixOperator::handler(
            50,
            super::handlers::parse_match_expression,
          ),
        ),
        (
          &[KeywordIs],
          InfixOperator::handler(50, |context, config| {
            context.parse_is_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordIs, KeywordNot],
          InfixOperator::handler(50, |context, config| {
            context.parse_is_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordOverlaps],
          InfixOperator::handler(50, |context, config| {
            context.parse_overlaps_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordSimilarTo],
          InfixOperator::handler(50, |context, config| {
            context.parse_similar_to_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordNot, KeywordSimilarTo],
          InfixOperator::handler(50, |context, config| {
            context.parse_similar_to_expression::<SqliteDialect>(config)
          }),
        ),
        // Post-call qualifiers
        (
          &[KeywordFormat],
          InfixOperator::handler(110, |context, config| {
            context.parse_format_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordFilter],
          InfixOperator::handler(110, |context, config| {
            context.parse_filter_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordOver],
          InfixOperator::handler(110, |context, config| {
            context.parse_over_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordWithinGroup],
          InfixOperator::handler(110, |context, config| {
            context.parse_within_group_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordIgnore, KeywordNulls],
          InfixOperator::handler(110, |context, config| {
            context.parse_postfix_keyword_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordRespect, KeywordNulls],
          InfixOperator::handler(110, |context, config| {
            context.parse_postfix_keyword_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordAt, KeywordTime, KeywordZone],
          InfixOperator::handler(110, |context, config| {
            context.parse_at_time_zone_expression::<SqliteDialect>(config)
          }),
        ),
      ]))
      // Postfix operators: add ISNULL, NOTNULL
      .with_postfix_operator_precedence({
        let map: SyntaxKindMap<PostfixOperator> = [
          (Arrow, PostfixOperator::new(10)),
          (FatArrow, PostfixOperator::new(10)),
          (LParen, PostfixOperator::new(100)),
          (LBracket, PostfixOperator::new(100)),
          // SQLite postfix null checks: produce UnaryExpression with Operator child
          (
            KeywordIsnull,
            PostfixOperator {
              precedence: 50,
              parse_fn: Some(super::handlers::parse_isnull_expression),
            },
          ),
          (
            KeywordNotnull,
            PostfixOperator {
              precedence: 50,
              parse_fn: Some(super::handlers::parse_notnull_expression),
            },
          ),
        ]
        .into_iter()
        .collect();
        map
      })
      // Expression prefix atoms: remove KeywordDate and KeywordMatch (prefix)
      .with_expression_prefix_atoms(DispatchTable::from_entries(&[
        (
          &[KeywordCase],
          crate::types::PrefixOperator::handler(0, |context, config| {
            context.parse_case_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordCast],
          crate::types::PrefixOperator::handler(0, |context, config| {
            context.parse_cast_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordExists],
          crate::types::PrefixOperator::handler(0, |context, config| {
            context.parse_exists_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordAny],
          crate::types::PrefixOperator::handler(0, |context, config| {
            context.parse_quantified_expression::<SqliteDialect>(
              config,
              crate::OreqlSyntaxKind::AnyExpression,
            )
          }),
        ),
        (
          &[KeywordSome],
          crate::types::PrefixOperator::handler(0, |context, config| {
            context.parse_quantified_expression::<SqliteDialect>(
              config,
              crate::OreqlSyntaxKind::SomeExpression,
            )
          }),
        ),
        (
          &[KeywordAll],
          crate::types::PrefixOperator::handler(0, |context, config| {
            context.parse_quantified_expression::<SqliteDialect>(
              config,
              crate::OreqlSyntaxKind::AllExpression,
            )
          }),
        ),
        (
          &[KeywordInterval],
          crate::types::PrefixOperator::handler(0, |context, config| {
            context.parse_interval_literal::<SqliteDialect>(config)
          }),
        ),
        // No KeywordDate (SQLite DATE() is a plain function call)
        (
          &[KeywordTime],
          crate::types::PrefixOperator::handler(0, |context, config| {
            context.parse_typed_literal::<SqliteDialect>(
              config,
              crate::OreqlSyntaxKind::TimeLiteral,
            )
          }),
        ),
        (
          &[KeywordTimestamp],
          crate::types::PrefixOperator::handler(0, |context, config| {
            context.parse_typed_literal::<SqliteDialect>(
              config,
              crate::OreqlSyntaxKind::TimestampLiteral,
            )
          }),
        ),
        (
          &[KeywordRow],
          crate::types::PrefixOperator::handler(0, |context, config| {
            context.parse_row_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordArray],
          crate::types::PrefixOperator::handler(0, |context, config| {
            context.parse_array_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordList, LBracket],
          crate::types::PrefixOperator::handler(0, |context, config| {
            context.parse_array_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordMap],
          crate::types::PrefixOperator::handler(0, |context, config| {
            context.parse_map_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordStruct],
          crate::types::PrefixOperator::handler(0, |context, config| {
            context.parse_struct_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordExtract],
          crate::types::PrefixOperator::handler(0, |context, config| {
            context.parse_extract_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordTrim],
          crate::types::PrefixOperator::handler(0, |context, config| {
            context.parse_trim_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordSubstring],
          crate::types::PrefixOperator::handler(0, |context, config| {
            context.parse_substring_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordSubstr],
          crate::types::PrefixOperator::handler(0, |context, config| {
            context.parse_substring_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordPosition],
          crate::types::PrefixOperator::handler(0, |context, config| {
            context.parse_position_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordOverlay],
          crate::types::PrefixOperator::handler(0, |context, config| {
            context.parse_overlay_expression::<SqliteDialect>(config)
          }),
        ),
        (
          &[KeywordConvert],
          crate::types::PrefixOperator::handler(0, |context, config| {
            context.parse_convert_expression::<SqliteDialect>(config)
          }),
        ),
        // No KeywordMatch (SQLite MATCH is infix, not prefix)
        // HexString: x'FF' -> BlobLiteral, 0xFF -> NumberLiteral
        (
          &[HexString],
          crate::types::PrefixOperator::handler(0, |context, _config| {
            context.parse_hex_literal::<SqliteDialect>()
          }),
        ),
      ]))
      // Begin post keyword: DEFERRED, IMMEDIATE, EXCLUSIVE
      .with_begin_post_keyword(SyntaxDispatchTable::from_entries(&[
        (
          &[KeywordDeferred],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[KeywordImmediate],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[KeywordExclusive],
          SyntaxDispatchEntry::keyword(1),
        ),
      ]))
      // Creatable objects: only objects supported by SQLite
      .with_creatable_objects(SyntaxDispatchTable::from_entries(&[
        (
          &[KeywordIndex],
          SyntaxDispatchEntry::handler(1, SqliteDialect::parse_create_index),
        ),
        (
          &[KeywordTable],
          SyntaxDispatchEntry::handler(1, SqliteDialect::parse_create_table),
        ),
        (
          &[KeywordTrigger],
          SyntaxDispatchEntry::handler(1, SqliteDialect::parse_create_trigger),
        ),
        (
          &[KeywordView],
          SyntaxDispatchEntry::handler(1, SqliteDialect::parse_create_view),
        ),
        // DATABASE, FUNCTION, PROCEDURE, SCHEMA, SEQUENCE, TYPE intentionally omitted
      ]))
      // CREATE TRIGGER post-ON: FOR EACH ROW, WHEN clause
      .with_create_trigger_post_on_properties(SyntaxDispatchTable::from_entries(&[
        (
          &[KeywordFor],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_trigger_granularity::<SqliteDialect>()
          }),
        ),
        (
          &[KeywordWhen],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_trigger_when_clause,
          ),
        ),
      ]))
      // Statements: remove unsupported, add END as COMMIT alias
      .with_statements(SyntaxDispatchTable::from_entries(&[
        // DDL
        (
          &[KeywordCreate],
          SyntaxDispatchEntry::handler(1, SqliteDialect::parse_create),
        ),
        (
          &[KeywordReplace],
          SyntaxDispatchEntry::handler(1, SqliteDialect::parse_create),
        ),
        (
          &[KeywordAlter],
          SyntaxDispatchEntry::handler(1, SqliteDialect::parse_alter),
        ),
        (
          &[KeywordDrop],
          SyntaxDispatchEntry::handler(1, SqliteDialect::parse_drop),
        ),
        // DML
        (
          &[KeywordInsert],
          SyntaxDispatchEntry::handler(1, SqliteDialect::parse_insert),
        ),
        (
          &[KeywordReplace, KeywordInto],
          SyntaxDispatchEntry::handler(1, SqliteDialect::parse_insert),
        ),
        (
          &[KeywordUpdate],
          SyntaxDispatchEntry::handler(1, SqliteDialect::parse_update),
        ),
        (
          &[KeywordDelete],
          SyntaxDispatchEntry::handler(1, SqliteDialect::parse_delete),
        ),
        (
          &[KeywordWith],
          SyntaxDispatchEntry::handler(1, SqliteDialect::parse_with_statement),
        ),
        (
          &[KeywordSelect],
          SyntaxDispatchEntry::handler(
            1,
            SqliteDialect::parse_dml_query_statement,
          ),
        ),
        (
          &[KeywordValues],
          SyntaxDispatchEntry::handler(
            1,
            SqliteDialect::parse_dml_query_statement,
          ),
        ),
        (
          &[KeywordFrom],
          SyntaxDispatchEntry::handler(
            1,
            SqliteDialect::parse_dml_query_statement,
          ),
        ),
        (
          &[LParen],
          SyntaxDispatchEntry::handler(
            1,
            SqliteDialect::parse_dml_query_statement,
          ),
        ),
        // TCL
        (
          &[KeywordBegin],
          SyntaxDispatchEntry::handler(1, SqliteDialect::parse_begin),
        ),
        (
          &[KeywordCommit],
          SyntaxDispatchEntry::handler(1, super::handlers::parse_sqlite_commit),
        ),
        // SQLite END is an alias for COMMIT
        (
          &[KeywordEnd],
          SyntaxDispatchEntry::handler(1, super::handlers::parse_sqlite_commit),
        ),
        (
          &[KeywordRollback],
          SyntaxDispatchEntry::handler(1, SqliteDialect::parse_rollback),
        ),
        // EXPLAIN
        (
          &[KeywordExplain],
          SyntaxDispatchEntry::handler(1, SqliteDialect::parse_explain),
        ),
        // Commands
        (
          &[KeywordDeclare],
          SyntaxDispatchEntry::handler(
            1,
            SqliteDialect::parse_declare_statement,
          ),
        ),
        (
          &[KeywordSavepoint],
          SyntaxDispatchEntry::handler(
            1,
            SqliteDialect::parse_savepoint_statement,
          ),
        ),
        (
          &[KeywordRelease],
          SyntaxDispatchEntry::handler(
            1,
            SqliteDialect::parse_release_savepoint_statement,
          ),
        ),
        (
          &[KeywordAnalyze],
          SyntaxDispatchEntry::handler(
            1,
            SqliteDialect::parse_analyze_statement,
          ),
        ),
        (
          &[KeywordVacuum],
          SyntaxDispatchEntry::handler(1, SqliteDialect::parse_vacuum_statement),
        ),
        (
          &[KeywordReindex],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_reindex_statement,
          ),
        ),
        (
          &[KeywordPragma],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_sqlite_pragma_statement,
          ),
        ),
        (
          &[KeywordAttach],
          SyntaxDispatchEntry::handler(1, SqliteDialect::parse_attach_statement),
        ),
        (
          &[KeywordDetach],
          SyntaxDispatchEntry::handler(1, SqliteDialect::parse_detach_statement),
        ),
        // Unsupported: SET, CALL, SHOW, COMMENT, USE, DESCRIBE, GRANT, REVOKE, MERGE, TRUNCATE
        // are intentionally omitted so they produce ErrorNode
      ]))
      // CTE modifiers: MATERIALIZED, NOT MATERIALIZED
      .with_cte_modifiers(SyntaxDispatchTable::from_entries(&[
        (
          &[KeywordMaterialized],
          SyntaxDispatchEntry::handler(10, |context| {
            context.parse_materialized_clause::<SqliteDialect>()
          }),
        ),
        (
          &[KeywordNot, KeywordMaterialized],
          SyntaxDispatchEntry::handler(10, |context| {
            context.parse_materialized_clause::<SqliteDialect>()
          }),
        ),
      ]))
      // USING module(args): extend to consume parenthesized module arguments
      .extend_create_table_post_body_properties(&[(
        &[KeywordUsing],
        SyntaxDispatchEntry::handler(1, |context| {
          context.builder.start_node();
          context.eat_next_significant_token::<SqliteDialect>(); // USING
          SqliteDialect::parse_identifier(context); // module name
          if context.is_at_significant_kind::<SqliteDialect>(LParen) {
            context.parse_parenthesized_expression_list::<SqliteDialect>();
          }
          context.builder.finish_node(UsingProperty);
        }),
      )])
      // INDEXED BY idx / NOT INDEXED: consume after FROM clause in SELECT
      .extend_select_post_from_clauses(&[
        (
          &[KeywordIndexedBy],
          SyntaxDispatchEntry::handler(5, |context| {
            context.eat_next_significant_token::<SqliteDialect>(); // INDEXED BY
            SqliteDialect::parse_identifier(context); // index name
          }),
        ),
        (
          &[KeywordNotIndexed],
          SyntaxDispatchEntry::handler(5, |context| {
            context.eat_next_significant_token::<SqliteDialect>(); // NOT INDEXED
          }),
        ),
      ])
      // INDEXED BY idx / NOT INDEXED: consume after table in UPDATE (before SET)
      .extend_update_post_table_clauses(&[
        (
          &[KeywordIndexedBy],
          SyntaxDispatchEntry::handler(1, |context| {
            context.eat_next_significant_token::<SqliteDialect>(); // INDEXED BY
            SqliteDialect::parse_identifier(context); // index name
          }),
        ),
        (
          &[KeywordNotIndexed],
          SyntaxDispatchEntry::handler(1, |context| {
            context.eat_next_significant_token::<SqliteDialect>(); // NOT INDEXED
          }),
        ),
      ])
      // INDEXED BY idx / NOT INDEXED: consume after FROM clause in DELETE
      // OFFSET after LIMIT in SQLite DELETE (SQLite grammar: LIMIT expr [OFFSET|, expr])
      .extend_delete_post_from_clauses(&[
        (
          &[KeywordIndexedBy],
          SyntaxDispatchEntry::handler(1, |context| {
            context.eat_next_significant_token::<SqliteDialect>(); // INDEXED BY
            SqliteDialect::parse_identifier(context); // index name
          }),
        ),
        (
          &[KeywordNotIndexed],
          SyntaxDispatchEntry::handler(1, |context| {
            context.eat_next_significant_token::<SqliteDialect>(); // NOT INDEXED
          }),
        ),
        (
          &[KeywordOffset],
          SyntaxDispatchEntry::unique_handler(45, SqliteDialect::parse_offset_clause),
        ),
      ])
      // OFFSET after LIMIT in SQLite UPDATE (SQLite grammar: LIMIT expr [OFFSET|, expr])
      .extend_update_post_set_clauses(&[(
        &[KeywordOffset],
        SyntaxDispatchEntry::unique_handler(45, SqliteDialect::parse_offset_clause),
      )])
      // SQLite EXPLAIN QUERY PLAN prefix
      .extend_explain_prefix_modifiers(&[(
        &[KeywordQuery, KeywordPlan],
        SyntaxDispatchEntry::keyword(1),
      )])
      // SQLite custom post-schema handler: STRICT, WITHOUT ROWID, comma-separated list
      .with_create_table_post_schema_handler(Some(
        super::handlers::parse_sqlite_create_table_post_schema,
      ))
      .build()
  });
