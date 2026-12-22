use std::sync::LazyLock;

use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{
  DialectParser, DialectParserConfig, PropertyEqMode, PropertyValueKind, TablePropertyConfig,
};
use crate::dialects::ClickhouseDialect;
use crate::types::{InfixOperator, PrefixOperator, SyntaxDispatchEntry, SyntaxDispatchTable};

pub static CLICKHOUSE_PARSER_CONFIG: LazyLock<DialectParserConfig<ClickhouseDialect>> =
  LazyLock::new(|| {
    let base = DialectParserConfig::<ClickhouseDialect>::default();
    DialectParserConfig::builder()
      // Add ClickHouse-specific post-FROM clauses to base entries
      .with_select_post_from_clauses(base.select_post_from_clauses.extend(&[
        (
          // `[LEFT | INNER] ARRAY JOIN` - ClickHouse array unnesting
          // Note: when preceded by LEFT or INNER, those keywords may be consumed
          // as bare table aliases by parse_from_tables (known limitation)
          &[KeywordArray, KeywordJoin],
          SyntaxDispatchEntry::handler(
            5,
            super::handlers::parse_clickhouse_array_join_clause,
          ),
        ),
        (
          &[KeywordPrewhere],
          SyntaxDispatchEntry::unique_handler(
            8,
            super::handlers::parse_clickhouse_prewhere_clause,
          ),
        ),
        (
          &[KeywordSettings],
          SyntaxDispatchEntry::unique_handler(
            90,
            super::handlers::parse_clickhouse_settings_clause,
          ),
        ),
        (
          &[KeywordFormat],
          SyntaxDispatchEntry::unique_handler(
            95,
            super::handlers::parse_clickhouse_format_clause,
          ),
        ),
        (
          &[KeywordInto, KeywordOutfile],
          SyntaxDispatchEntry::unique_handler(
            93,
            super::handlers::parse_clickhouse_outfile_clause,
          ),
        ),
      ]))
      .with_order_by_post_items(SyntaxDispatchTable::from_entries(&[
        // ORDER BY col WITH FILL [FROM n] [TO m] [STEP s] [INTERPOLATE (...)]
        (
          &[KeywordWith, KeywordFill],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_clickhouse_with_fill_clause,
          ),
        ),
      ]))
      .with_group_by_post_items(SyntaxDispatchTable::from_entries(&[
        // GROUP BY expr WITH ROLLUP
        (
          &[KeywordWith, KeywordRollup],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_clickhouse_with_rollup_clause,
          ),
        ),
        // GROUP BY expr WITH CUBE
        (
          &[KeywordWith, KeywordCube],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_clickhouse_with_cube_clause,
          ),
        ),
        // GROUP BY expr WITH TOTALS
        (
          &[KeywordWith, KeywordTotals],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_clickhouse_with_totals_clause,
          ),
        ),
      ]))
      .with_limit_post_modifiers(SyntaxDispatchTable::from_entries(&[
        // LIMIT n BY col1 [, col2]
        (
          &[KeywordBy],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_clickhouse_limit_by_clause,
          ),
        ),
        // LIMIT n WITH TIES
        (
          &[KeywordWith, KeywordTies],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_clickhouse_limit_with_ties,
          ),
        ),
      ]))
      .with_alter_table_actions(base.alter_table_actions.extend(&[
        (
          &[KeywordUpdate],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_update,
          ),
        ),
        (
          &[KeywordDelete],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_delete,
          ),
        ),
        (
          &[KeywordClear, KeywordColumn],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_clear_column,
          ),
        ),
        (
          &[KeywordComment, KeywordColumn],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_comment_column,
          ),
        ),
        (
          &[KeywordModify, KeywordColumn],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_modify_column,
          ),
        ),
        (
          &[KeywordMaterialize, KeywordColumn],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_materialize_column,
          ),
        ),
        (
          &[KeywordDetach, KeywordPartition],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_detach_partition,
          ),
        ),
        (
          &[KeywordDetach, KeywordPart],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_detach_partition,
          ),
        ),
        (
          &[KeywordDrop, KeywordPartition],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_drop_partition,
          ),
        ),
        (
          &[KeywordDrop, KeywordPart],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_drop_partition,
          ),
        ),
        (
          &[KeywordDrop, KeywordDetached],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_drop_partition,
          ),
        ),
        (
          &[KeywordAttach, KeywordPartition],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_attach_partition,
          ),
        ),
        (
          &[KeywordAttach, KeywordPart],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_attach_partition,
          ),
        ),
        (
          &[KeywordReplace, KeywordPartition],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_replace_partition,
          ),
        ),
        (
          &[KeywordMove, KeywordPartition],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_move_partition,
          ),
        ),
        (
          &[KeywordMove, KeywordPart],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_move_partition,
          ),
        ),
        (
          &[KeywordFreeze],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_freeze_partition,
          ),
        ),
        (
          &[KeywordUnfreeze],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_unfreeze_partition,
          ),
        ),
        (
          &[KeywordFetch, KeywordPartition],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_fetch_partition,
          ),
        ),
        (
          &[KeywordFetch, KeywordPart],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_fetch_partition,
          ),
        ),
        (
          &[KeywordAdd, KeywordIndex],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_add_index,
          ),
        ),
        (
          &[KeywordDrop, KeywordIndex],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_drop_index,
          ),
        ),
        (
          &[KeywordMaterialize, KeywordIndex],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_materialize_index,
          ),
        ),
        (
          &[KeywordClear, KeywordIndex],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_clear_index,
          ),
        ),
        (
          &[KeywordAdd, KeywordProjection],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_add_projection,
          ),
        ),
        (
          &[KeywordDrop, KeywordProjection],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_drop_projection,
          ),
        ),
        (
          &[KeywordMaterialize, KeywordProjection],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_materialize_projection,
          ),
        ),
        (
          &[KeywordClear, KeywordProjection],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_clear_projection,
          ),
        ),
        (
          &[KeywordAdd, KeywordStatistics],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_add_statistics,
          ),
        ),
        (
          &[KeywordModify, KeywordStatistics],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_modify_statistics,
          ),
        ),
        (
          &[KeywordDrop, KeywordStatistics],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_drop_statistics,
          ),
        ),
        (
          &[KeywordClear, KeywordStatistics],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_clear_statistics,
          ),
        ),
        (
          &[KeywordMaterialize, KeywordStatistics],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_materialize_statistics,
          ),
        ),
        (
          &[KeywordModify, KeywordQuery],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_modify_query,
          ),
        ),
        (
          &[KeywordModify, KeywordOrderBy],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_modify_order_by,
          ),
        ),
        (
          &[KeywordModify, KeywordSample, KeywordBy],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_modify_sample_by,
          ),
        ),
        (
          &[KeywordModify, KeywordTtl],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_modify_ttl,
          ),
        ),
        (
          &[KeywordRemove, KeywordTtl],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_remove_ttl,
          ),
        ),
        (
          &[KeywordModify, KeywordSettings],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_modify_setting,
          ),
        ),
        (
          &[KeywordReset, KeywordSettings],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_alter_table_reset_setting,
          ),
        ),
      ]))
      .with_infix_operators(base.infix_operators.extend(&[
        // ClickHouse NULL-safe equality
        (&[NullSafeEq], InfixOperator::left(40)),
        // ClickHouse AT TIME ZONE
        (
          &[KeywordAt, KeywordTime, KeywordZone],
          InfixOperator::handler(90, |context, config| {
            context.parse_at_time_zone_expression::<ClickhouseDialect>(config)
          }),
        ),
        // ClickHouse PostgreSQL-style regex operators
        (&[Tilde], InfixOperator::left(50)),
        (&[TildeStar], InfixOperator::left(50)),
        (
          &[ExclamationTilde],
          InfixOperator::left(50),
        ),
        (
          &[ExclamationTildeStar],
          InfixOperator::left(50),
        ),
        (
          // `col GLOBAL IN (...)` - ClickHouse broadcast IN predicate
          &[KeywordGlobal, KeywordIn],
          InfixOperator::handler(
            50,
            super::handlers::parse_clickhouse_global_in_expression,
          ),
        ),
        (
          // `col GLOBAL NOT IN (...)` - ClickHouse broadcast NOT IN predicate
          &[KeywordGlobal, KeywordNot, KeywordIn],
          InfixOperator::handler(
            50,
            super::handlers::parse_clickhouse_global_in_expression,
          ),
        ),
        (
          // `expr APPLY(func)` - ClickHouse COLUMNS postfix modifier
          &[KeywordApply],
          InfixOperator::handler(
            200,
            super::handlers::parse_clickhouse_apply_modifier,
          ),
        ),
      ]))
      .with_expression_prefix_atoms(base.expression_prefix_atoms.extend(&[
        (
          // ClickHouse `[expr, ...]` array literal (shorthand without ARRAY keyword)
          &[LBracket],
          PrefixOperator::handler(
            0,
            super::handlers::parse_clickhouse_array_literal,
          ),
        ),
        (
          // ClickHouse `lambda params: expr` colon-lambda form
          &[KeywordLambda],
          PrefixOperator::handler(
            0,
            super::handlers::parse_clickhouse_lambda_colon,
          ),
        ),
      ]))
      .with_table_expression_postfixes(
        base.table_expression_postfixes.extend(&[(
          &[KeywordSample],
          SyntaxDispatchEntry::handler(
            10,
            super::handlers::parse_clickhouse_sample_clause,
          ),
        )]),
      )
      .extend_create_table_post_name_properties(&[(
        // `ON CLUSTER cluster_name` for ClickHouse distributed DDL
        &[KeywordOn, KeywordCluster],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_clickhouse_on_cluster,
        ),
      )])
      .extend_column_constraints(&[
        (
          // CODEC(LZ4): column compression codec
          &[KeywordCodec],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_clickhouse_codec_constraint,
          ),
        ),
        (
          // STATISTICS(type): column statistics
          &[KeywordStatistics],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_clickhouse_statistics_constraint,
          ),
        ),
        (
          // MATERIALIZED expr: computed column (materialized)
          &[KeywordMaterialized],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_clickhouse_column_expression_constraint,
          ),
        ),
        (
          // ALIAS expr: computed column (alias, never stored)
          &[KeywordAlias],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_clickhouse_column_expression_constraint,
          ),
        ),
        (
          // EPHEMERAL [val]: ephemeral column (insert-only, not stored)
          &[KeywordEphemeral],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_clickhouse_column_expression_constraint,
          ),
        ),
        (
          // TTL expr: per-column TTL expression
          &[KeywordTtl],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_clickhouse_ttl_clause,
          ),
        ),
      ])
      .extend_create_table_post_body_properties(&[
        (
          // `TTL expr`: table-level TTL expression
          &[KeywordTtl],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_clickhouse_ttl_clause,
          ),
        ),
        (
          // `SETTINGS key=val [, ...]`: per-table settings
          &[KeywordSettings],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_clickhouse_create_table_settings,
          ),
        ),
        (
          // `PRIMARY KEY expr`: table-level primary key (ClickHouse uses expressions, not just column lists)
          &[KeywordPrimaryKey],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_table_property::<ClickhouseDialect>(&TablePropertyConfig {
              node_kind: PrimaryKeyProperty,
              prefix: &[KeywordPrimaryKey],
              eq: PropertyEqMode::None,
              value: PropertyValueKind::ExpressionList,
            })
          }),
        ),
        (
          // `SAMPLE BY expr`: table-level sampling expression
          &[KeywordSample, KeywordBy],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_clickhouse_sample_by_clause,
          ),
        ),
      ])
      .extend_create_view_post_name_properties(&[
        (
          // `ON CLUSTER cluster_name` for ClickHouse distributed DDL
          &[KeywordOn, KeywordCluster],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_clickhouse_on_cluster,
          ),
        ),
        (
          // `TO target` clause for ClickHouse MATERIALIZED VIEW
          &[KeywordTo],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_clickhouse_materialized_view_to_clause,
          ),
        ),
        (
          // `POPULATE`: fill materialized view on creation
          &[KeywordPopulate],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          // `REFRESH EVERY n UNIT`: refreshable materialized view schedule
          &[KeywordRefresh, KeywordEvery],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_clickhouse_refresh_every,
          ),
        ),
        (
          // `ENGINE = engine`: storage engine for materialized views
          &[KeywordEngine],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_table_property::<ClickhouseDialect>(&TablePropertyConfig {
              node_kind: EngineProperty,
              prefix: &[KeywordEngine],
              eq: PropertyEqMode::Optional,
              value: PropertyValueKind::Expression,
            })
          }),
        ),
        (
          // `ORDER BY expr`: sort key for materialized view engine
          &[KeywordOrderBy],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_table_property::<ClickhouseDialect>(&TablePropertyConfig {
              node_kind: SortByProperty,
              prefix: &[KeywordOrderBy],
              eq: PropertyEqMode::None,
              value: PropertyValueKind::ExpressionList,
            })
          }),
        ),
      ])
      .with_allowed_unquoted_identifier_tokens(
        base.allowed_unquoted_identifier_tokens
          - KeywordPrewhere
          - KeywordSettings
          - KeywordFormat
          - KeywordOutfile
          - KeywordTtl,
      )
      .with_table_alias_tokens(
        base.table_alias_tokens
          - KeywordPrewhere
          - KeywordSettings
          - KeywordArray
          - KeywordFormat
          - KeywordOutfile
          - KeywordSample
          - KeywordTtl
          - KeywordApply,
      )
      // ClickHouse CREATE DATABASE ... ENGINE = ... property
      .extend_create_database_properties(&[(
        &[KeywordEngine],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<ClickhouseDialect>(&TablePropertyConfig {
            node_kind: EngineProperty,
            prefix: &[KeywordEngine],
            eq: PropertyEqMode::Optional,
            value: PropertyValueKind::Expression,
          })
        }),
      )])
      // ClickHouse CREATE USER: IDENTIFIED WITH method BY 'password'
      .with_create_user_properties(base.create_user_properties.extend(&[(
        &[KeywordIdentified],
        SyntaxDispatchEntry::handler(1, |context| {
          context.eat_next_significant_token::<ClickhouseDialect>(); // IDENTIFIED
          context.eat_if::<ClickhouseDialect>(KeywordWith); // WITH
          // Authentication method (plaintext_password, sha256_password, etc.) - Identifier
          if matches!(
            context.next_significant_kind::<ClickhouseDialect>(),
            Identifier
          ) {
            context.eat_next_significant_token::<ClickhouseDialect>(); // method
          }
          if context.eat_if::<ClickhouseDialect>(KeywordBy) {
            ClickhouseDialect::parse_expression(context); // 'password'
          }
        }),
      )]))
      // ClickHouse-specific statements: OPTIMIZE, SYSTEM, KILL, EXCHANGE TABLES, CHECK TABLE, RENAME TABLE
      .extend_creatable_objects(&[(
        &[KeywordDictionary],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_clickhouse_create_dictionary,
        ),
      )])
      .with_statements(base.statements.extend(&[
        (
          &[KeywordOptimize],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_optimize_table_statement,
          ),
        ),
        (
          &[KeywordSystem],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_system_statement,
          ),
        ),
        (
          &[KeywordKill],
          SyntaxDispatchEntry::handler(1, super::handlers::parse_kill_statement),
        ),
        (
          &[KeywordExchange],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_exchange_tables_statement,
          ),
        ),
        (
          &[KeywordCheck, KeywordTable],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_check_table_statement,
          ),
        ),
        (
          &[KeywordRename, KeywordTable],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_rename_table_statement,
          ),
        ),
        (
          &[KeywordDetach, KeywordTable],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_detach_table_statement,
          ),
        ),
        (
          &[KeywordAttach, KeywordTable],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_attach_table_statement,
          ),
        ),
      ]))
      .build()
  });
