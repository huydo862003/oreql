use std::sync::LazyLock;

use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, DialectParserConfig};
use crate::dialects::SparkDialect;
use crate::dialects::hive::handlers::parse_transform_clause;
use crate::types::SyntaxDispatchEntry;

pub static SPARK_PARSER_CONFIG: LazyLock<DialectParserConfig<SparkDialect>> = LazyLock::new(|| {
  let base = DialectParserConfig::<SparkDialect>::default();
  DialectParserConfig::builder()
    .with_select_transform_handler(Some(parse_transform_clause))
    .with_select_post_from_clauses(base.select_post_from_clauses.extend(&[
      (
        &[KeywordLateralView],
        SyntaxDispatchEntry::handler(
          5,
          super::handlers::parse_lateral_view_clause,
        ),
      ),
      (
        &[KeywordSortBy],
        SyntaxDispatchEntry::unique_handler(
          66,
          super::handlers::parse_sort_by_clause,
        ),
      ),
      (
        &[KeywordClusterBy],
        SyntaxDispatchEntry::unique_handler(
          67,
          super::handlers::parse_cluster_by_clause,
        ),
      ),
      (
        &[KeywordDistributeBy],
        SyntaxDispatchEntry::unique_handler(
          68,
          super::handlers::parse_distribute_by_clause,
        ),
      ),
    ]))
    .with_explain_prefix_modifiers(base.explain_prefix_modifiers.extend(&[
      // EXPLAIN EXTENDED | CODEGEN | COST | FORMATTED
      (
        &[KeywordExtended],
        SyntaxDispatchEntry::keyword(1),
      ),
      (
        &[KeywordCodegen],
        SyntaxDispatchEntry::keyword(1),
      ),
      (
        &[KeywordCost],
        SyntaxDispatchEntry::keyword(1),
      ),
      (
        &[KeywordFormatted],
        SyntaxDispatchEntry::keyword(1),
      ),
    ]))
    .with_analyze_prefix_modifiers(base.analyze_prefix_modifiers.extend(&[
      // ANALYZE TABLE t -> TABLE is a prefix modifier before the table name
      (
        &[KeywordTable],
        SyntaxDispatchEntry::keyword(1),
      ),
    ]))
    .with_analyze_post_table_properties(
      base.analyze_post_table_properties.extend(&[
        // COMPUTE STATISTICS [NOSCAN | FOR COLUMNS col1, ...]
        (
          &[KeywordCompute, KeywordStatistics, KeywordNoscan],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[KeywordCompute, KeywordStatistics],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[KeywordNoscan],
          SyntaxDispatchEntry::keyword(1),
        ),
      ]),
    )
    .with_table_alias_tokens(
      base.table_alias_tokens
        - KeywordSortBy
        - KeywordClusterBy
        - KeywordLateralView
        - KeywordDistributeBy,
    )
    // Spark: CREATE [GLOBAL TEMPORARY | TEMPORARY] VIEW v AS SELECT
    // The combined entry is needed so GLOBAL TEMPORARY is consumed together as a single
    // prefix unit; without it, GLOBAL (rank 2) would block TEMPORARY (rank 1) from matching
    .with_create_view_prefix_modifiers(
      base.create_view_prefix_modifiers.extend(&[
        (
          &[KeywordGlobal, KeywordTemporary],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[KeywordTemporary],
          SyntaxDispatchEntry::keyword(1),
        ),
      ]),
    )
    // Spark CREATE [TEMPORARY] FUNCTION f AS 'class' [USING JAR|FILE|ARCHIVE '...']
    .with_create_routine_prefix_modifiers(
      base.create_routine_prefix_modifiers.extend(&[(
        &[KeywordTemporary],
        SyntaxDispatchEntry::keyword(1),
      )]),
    )
    // Spark CREATE FUNCTION: RETURNS type, LANGUAGE lang, CALLED ON NULL INPUT, DETERMINISTIC
    .with_create_function_properties(
      base.create_function_properties.extend(&[
        (
          &[KeywordCalled],
          SyntaxDispatchEntry::handler(30, |context| {
            context.eat_next_significant_token::<SparkDialect>(); // CALLED
            context.eat_if::<SparkDialect>(KeywordOn);
            context.eat_if::<SparkDialect>(KeywordNull);
            context.eat_if::<SparkDialect>(KeywordInput);
          }),
        ),
        (
          &[KeywordDeterministic],
          SyntaxDispatchEntry::keyword(30),
        ),
        (
          // USING JAR|FILE|ARCHIVE 'path' [, ...] - Hive-style UDF resource loading
          &[KeywordUsing],
          SyntaxDispatchEntry::handler(40, |context| {
            context.eat_next_significant_token::<SparkDialect>(); // USING
            loop {
              context.eat_next_significant_token::<SparkDialect>(); // JAR|FILE|ARCHIVE
              SparkDialect::parse_expression(context); // path
              if !context.eat_if::<SparkDialect>(Comma) {
                break;
              }
            }
          }),
        ),
      ]),
    )
    // Spark ALTER COLUMN: TYPE new_type (v2), FIRST (v2)
    .with_alter_column_actions(base.alter_column_actions.extend(&[(
      &[KeywordFirst],
      SyntaxDispatchEntry::handler(10, |context| {
        context.parse_alter_column_first::<SparkDialect>()
      }),
    )]))
    // Spark ALTER VIEW: AS SELECT, SET TBLPROPERTIES, UNSET TBLPROPERTIES
    .with_alter_object_actions(base.alter_object_actions.extend(&[
      (
        &[KeywordAs],
        SyntaxDispatchEntry::handler(5, |context| {
          context.eat_next_significant_token::<SparkDialect>(); // AS
          SparkDialect::parse_statement(context);
        }),
      ),
      (
        &[KeywordSet, KeywordTblproperties],
        SyntaxDispatchEntry::handler(5, |context| {
          context.builder.start_node();
          context.eat_next_significant_token::<SparkDialect>(); // SET
          context.eat_if::<SparkDialect>(KeywordTblproperties);
          SparkDialect::parse_atom(context);
          context.builder.finish_node(AlterSetTblpropertiesClause);
        }),
      ),
      (
        &[KeywordUnset, KeywordTblproperties],
        SyntaxDispatchEntry::handler(5, |context| {
          context.builder.start_node();
          context.eat_next_significant_token::<SparkDialect>(); // UNSET
          context.eat_if::<SparkDialect>(KeywordTblproperties);
          SparkDialect::parse_atom(context);
          context.builder.finish_node(AlterUnsetTblpropertiesClause);
        }),
      ),
    ]))
    // Spark-specific top-level statements: CLEAR CACHE, RESET config_key
    .with_set_special_forms(base.set_special_forms.extend(&[(
      // SET VAR name = expr (Spark SQL compound statement variable assignment)
      &[KeywordVar],
      SyntaxDispatchEntry::handler(1, |context| {
        context.eat_next_significant_token::<SparkDialect>(); // VAR
        SparkDialect::parse_identifier(context);
        if matches!(
          context.next_significant_kind::<SparkDialect>(),
          Eq | ColonEq
        ) {
          context.eat_next_significant_token::<SparkDialect>();
          SparkDialect::parse_expression(context);
        }
      }),
    )]))
    .with_statements(base.statements.extend(&[
      (
        // Spark BEGIN ... END compound statement (higher priority than transaction BEGIN)
        &[KeywordBegin],
        SyntaxDispatchEntry::handler(5, |context| {
          context.parse_compound_statement::<SparkDialect>()
        }),
      ),
      (
        &[KeywordClear, KeywordCache],
        SyntaxDispatchEntry::handler(1, |context| {
          context.builder.start_node();
          context.eat_next_significant_token::<SparkDialect>(); // CLEAR
          context.eat_next_significant_token::<SparkDialect>(); // CACHE
          context.builder.finish_node(ClearCacheStatement);
        }),
      ),
      (
        &[KeywordReset],
        SyntaxDispatchEntry::handler(1, |context| {
          context.builder.start_node();
          context.eat_next_significant_token::<SparkDialect>(); // RESET
          SparkDialect::parse_name_reference(context);
          context.builder.finish_node(ResetStatement);
        }),
      ),
      (
        &[KeywordDeclare],
        SyntaxDispatchEntry::handler(1, SparkDialect::parse_declare_statement),
      ),
      (
        &[KeywordLoad],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_spark_load_data,
        ),
      ),
      (
        &[KeywordExport],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_spark_export_to,
        ),
      ),
    ]))
    .with_create_table_post_name_properties(
      base.create_table_post_name_properties.extend(&[
        (
          // Spark OPTIONS ('key' 'value'): space-separated pairs without = (higher priority than base)
          &[KeywordOptions],
          SyntaxDispatchEntry::handler(5, super::handlers::parse_spark_options),
        ),
        (
          &[KeywordPartitionedBy],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_spark_partitioned_by,
          ),
        ),
        (
          &[KeywordPartitionedByUnderscore],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_spark_partitioned_by,
          ),
        ),
      ]),
    )
    .with_create_table_post_schema_properties(
      base.create_table_post_schema_properties.extend(&[
        (
          // Spark OPTIONS ('key' 'value'): space-separated pairs without = (higher priority than base)
          &[KeywordOptions],
          SyntaxDispatchEntry::handler(5, super::handlers::parse_spark_options),
        ),
        (
          &[KeywordPartitionedBy],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_spark_partitioned_by,
          ),
        ),
        (
          &[KeywordPartitionedByUnderscore],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_spark_partitioned_by,
          ),
        ),
        (
          &[KeywordClusteredBy],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_spark_clustered_by,
          ),
        ),
      ]),
    )
    .with_create_table_post_body_properties(
      base.create_table_post_body_properties.extend(&[(
        // Spark OPTIONS ('key' 'value'): space-separated pairs without = (higher priority than base)
        &[KeywordOptions],
        SyntaxDispatchEntry::handler(5, super::handlers::parse_spark_options),
      )]),
    )
    .with_table_expression_postfixes(
      base.table_expression_postfixes.extend(&[(
        // Spark TABLESAMPLE (BUCKET b OUT OF n [ON col]) or standard sampling
        &[KeywordTableSample],
        SyntaxDispatchEntry::handler(
          10,
          super::handlers::parse_spark_tablesample,
        ),
      )]),
    )
    .with_from_tables_handler(Some(
      super::handlers::parse_spark_from_tables,
    ))
    .build()
});
