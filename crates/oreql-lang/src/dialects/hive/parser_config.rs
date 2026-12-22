use std::sync::LazyLock;

use crate::OreqlSyntaxKind::{self, *};
use crate::base_dialect::{
  DialectParser, DialectParserConfig, ObjectHandlerConfig, ObjectTargetKind, PropertyEqMode,
  PropertyValueKind, TablePropertyConfig,
};
use crate::dialects::HiveDialect;
use crate::dialects::hive::handlers::parse_transform_clause;
use crate::types::{
  DispatchTable, InfixOperator, PostfixOperator, PrefixOperator, SyntaxDispatchEntry,
  SyntaxDispatchTable, SyntaxKindMap,
};

pub static HIVE_PARSER_CONFIG: LazyLock<DialectParserConfig<HiveDialect>> = LazyLock::new(|| {
  let base = DialectParserConfig::<HiveDialect>::default();
  DialectParserConfig::builder()
    .with_select_transform_handler(Some(parse_transform_clause))
    // Infix operators
    .with_infix_operators(DispatchTable::from_entries(&[
      (&[KeywordOr], InfixOperator::left(20)),
      (&[KeywordAnd], InfixOperator::left(30)),
      (&[Eq], InfixOperator::left(40)),
      (&[DEq], InfixOperator::left(40)),
      (&[Neq], InfixOperator::left(40)),
      (&[LtGt], InfixOperator::left(40)),
      (&[Gt], InfixOperator::left(60)),
      (&[Gte], InfixOperator::left(60)),
      (&[Lt], InfixOperator::left(60)),
      (&[Lte], InfixOperator::left(60)),
      (&[Amp], InfixOperator::left(70)),
      (&[Caret], InfixOperator::left(70)),
      (&[Pipe], InfixOperator::left(70)),
      (&[DPipe], InfixOperator::left(80)),
      (&[Minus], InfixOperator::left(80)),
      (&[Plus], InfixOperator::left(80)),
      (&[KeywordMod], InfixOperator::left(80)),
      (&[Percent], InfixOperator::left(80)),
      (&[KeywordDiv], InfixOperator::left(90)),
      (&[Slash], InfixOperator::left(90)),
      (&[Star], InfixOperator::left(90)),
      (
        &[Dot],
        InfixOperator::handler(130, |context, config| {
          context.parse_dot_expression::<HiveDialect>(config)
        }),
      ),
      (
        &[DotColon],
        InfixOperator::handler(120, |context, config| {
          context.parse_type_cast_expression::<HiveDialect>(config)
        }),
      ),
      (
        &[DColon],
        InfixOperator::handler(120, |context, config| {
          context.parse_type_cast_expression::<HiveDialect>(config)
        }),
      ),
      (
        &[KeywordBetween],
        InfixOperator::handler(50, |context, config| {
          context.parse_between_expression::<HiveDialect>(config)
        }),
      ),
      (
        &[KeywordNot, KeywordBetween],
        InfixOperator::handler(50, |context, config| {
          context.parse_between_expression::<HiveDialect>(config)
        }),
      ),
      (
        &[KeywordIn],
        InfixOperator::handler(50, |context, config| {
          context.parse_in_expression::<HiveDialect>(config)
        }),
      ),
      (
        &[KeywordNot, KeywordIn],
        InfixOperator::handler(50, |context, config| {
          context.parse_in_expression::<HiveDialect>(config)
        }),
      ),
      (
        &[KeywordLike],
        InfixOperator::handler(50, |context, config| {
          context.parse_like_expression::<HiveDialect>(config)
        }),
      ),
      (
        &[KeywordNot, KeywordLike],
        InfixOperator::handler(50, |context, config| {
          context.parse_like_expression::<HiveDialect>(config)
        }),
      ),
      (
        &[KeywordRlike],
        InfixOperator::handler(50, |context, config| {
          context.parse_rlike_expression::<HiveDialect>(config)
        }),
      ),
      (
        &[KeywordNot, KeywordRlike],
        InfixOperator::handler(50, |context, config| {
          context.parse_rlike_expression::<HiveDialect>(config)
        }),
      ),
      (
        &[KeywordRegexp],
        InfixOperator::handler(50, |context, config| {
          context.parse_rlike_expression::<HiveDialect>(config)
        }),
      ),
      (
        &[KeywordNot, KeywordRegexp],
        InfixOperator::handler(50, |context, config| {
          context.parse_rlike_expression::<HiveDialect>(config)
        }),
      ),
      (
        &[KeywordIs],
        InfixOperator::handler(50, |context, config| {
          context.parse_is_expression::<HiveDialect>(config)
        }),
      ),
      (
        &[KeywordIs, KeywordNot],
        InfixOperator::handler(50, |context, config| {
          context.parse_is_expression::<HiveDialect>(config)
        }),
      ),
      (
        &[KeywordFilter],
        InfixOperator::handler(110, |context, config| {
          context.parse_filter_expression::<HiveDialect>(config)
        }),
      ),
      (
        &[KeywordOver],
        InfixOperator::handler(110, |context, config| {
          context.parse_over_expression::<HiveDialect>(config)
        }),
      ),
      (
        &[KeywordWithinGroup],
        InfixOperator::handler(110, |context, config| {
          context.parse_within_group_expression::<HiveDialect>(config)
        }),
      ),
      (
        &[KeywordIgnore, KeywordNulls],
        InfixOperator::handler(110, |context, config| {
          context.parse_postfix_keyword_expression::<HiveDialect>(config)
        }),
      ),
      (
        &[KeywordRespect, KeywordNulls],
        InfixOperator::handler(110, |context, config| {
          context.parse_postfix_keyword_expression::<HiveDialect>(config)
        }),
      ),
    ]))
    // Postfix operators
    .with_postfix_operator_precedence({
      let map: SyntaxKindMap<PostfixOperator> = [
        (Arrow, PostfixOperator::new(10)),
        (FatArrow, PostfixOperator::new(10)),
        (LParen, PostfixOperator::new(100)),
        (LBracket, PostfixOperator::new(100)),
      ]
      .into_iter()
      .collect();
      map
    })
    // Expression prefix atoms
    .with_expression_prefix_atoms(DispatchTable::from_entries(&[
      (
        &[KeywordCase],
        PrefixOperator::handler(0, |context, config| {
          context.parse_case_expression::<HiveDialect>(config)
        }),
      ),
      (
        &[KeywordCast],
        PrefixOperator::handler(0, |context, config| {
          context.parse_cast_expression::<HiveDialect>(config)
        }),
      ),
      (
        &[KeywordExists],
        PrefixOperator::handler(0, |context, config| {
          context.parse_exists_expression::<HiveDialect>(config)
        }),
      ),
      (
        &[KeywordAny],
        PrefixOperator::handler(0, |context, config| {
          context.parse_quantified_expression::<HiveDialect>(
            config,
            crate::OreqlSyntaxKind::AnyExpression,
          )
        }),
      ),
      (
        &[KeywordSome],
        PrefixOperator::handler(0, |context, config| {
          context.parse_quantified_expression::<HiveDialect>(
            config,
            crate::OreqlSyntaxKind::SomeExpression,
          )
        }),
      ),
      (
        &[KeywordAll],
        PrefixOperator::handler(0, |context, config| {
          context.parse_quantified_expression::<HiveDialect>(
            config,
            crate::OreqlSyntaxKind::AllExpression,
          )
        }),
      ),
      (
        &[KeywordInterval],
        PrefixOperator::handler(0, |context, config| {
          context.parse_interval_literal::<HiveDialect>(config)
        }),
      ),
      (
        &[KeywordDate],
        PrefixOperator::handler(0, |context, config| {
          context.parse_typed_literal::<HiveDialect>(
            config,
            crate::OreqlSyntaxKind::DateLiteral,
          )
        }),
      ),
      (
        &[KeywordTimestamp],
        PrefixOperator::handler(0, |context, config| {
          context.parse_typed_literal::<HiveDialect>(
            config,
            crate::OreqlSyntaxKind::TimestampLiteral,
          )
        }),
      ),
      (
        &[KeywordRow],
        PrefixOperator::handler(0, |context, config| {
          context.parse_row_expression::<HiveDialect>(config)
        }),
      ),
      (
        &[KeywordArray],
        PrefixOperator::handler(0, |context, config| {
          context.parse_array_expression::<HiveDialect>(config)
        }),
      ),
      (
        &[KeywordMap],
        PrefixOperator::handler(0, |context, config| {
          context.parse_map_expression::<HiveDialect>(config)
        }),
      ),
      (
        &[KeywordStruct],
        PrefixOperator::handler(0, |context, config| {
          context.parse_struct_expression::<HiveDialect>(config)
        }),
      ),
      (
        &[KeywordExtract],
        PrefixOperator::handler(0, |context, config| {
          context.parse_extract_expression::<HiveDialect>(config)
        }),
      ),
      (
        &[KeywordTrim],
        PrefixOperator::handler(0, |context, config| {
          context.parse_trim_expression::<HiveDialect>(config)
        }),
      ),
      (
        &[KeywordSubstring],
        PrefixOperator::handler(0, |context, config| {
          context.parse_substring_expression::<HiveDialect>(config)
        }),
      ),
      (
        &[KeywordSubstr],
        PrefixOperator::handler(0, |context, config| {
          context.parse_substring_expression::<HiveDialect>(config)
        }),
      ),
    ]))
    // SELECT clauses between SELECT and FROM: LATERAL VIEW can precede FROM in Hive
    .with_select_post_select_clauses(
      base.select_post_select_clauses.extend(&[(
        &[KeywordLateralView],
        SyntaxDispatchEntry::handler(
          5,
          super::handlers::parse_lateral_view_clause,
        ),
      )]),
    )
    // SELECT post-FROM clauses: LATERAL VIEW + standard + Hive-specific DISTRIBUTE BY / SORT BY / CLUSTER BY
    .with_select_post_from_clauses(SyntaxDispatchTable::from_entries(&[
      (
        &[KeywordLateralView],
        SyntaxDispatchEntry::handler(
          5,
          super::handlers::parse_lateral_view_clause,
        ),
      ),
      (
        &[KeywordWhere],
        SyntaxDispatchEntry::unique_handler(10, HiveDialect::parse_where_clause),
      ),
      (
        &[KeywordGroupBy],
        SyntaxDispatchEntry::unique_handler(20, HiveDialect::parse_group_by_clause),
      ),
      (
        &[KeywordHaving],
        SyntaxDispatchEntry::unique_handler(30, HiveDialect::parse_having_clause),
      ),
      (
        &[KeywordWindow],
        SyntaxDispatchEntry::unique_handler(40, HiveDialect::parse_window_clause),
      ),
      (
        &[KeywordOrderBy],
        SyntaxDispatchEntry::unique_handler(60, HiveDialect::parse_order_by_clause),
      ),
      (
        &[KeywordDistributeBy],
        SyntaxDispatchEntry::unique_handler(
          65,
          super::handlers::parse_distribute_by_clause,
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
        &[KeywordLimit],
        SyntaxDispatchEntry::unique_handler(70, HiveDialect::parse_limit_clause),
      ),
      (
        &[KeywordOffset],
        SyntaxDispatchEntry::unique_handler(75, HiveDialect::parse_offset_clause),
      ),
    ]))
    // CREATE TABLE post-name properties: extend base with Hive storage format entries
    // so schema-less CTAS like `CREATE TABLE t STORED AS PARQUET AS SELECT ...` works
    .with_create_table_post_name_properties(
      base.create_table_post_name_properties.extend(&[
        (
          &[KeywordPartitionBy],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_partitioned_by_property,
          ),
        ),
        (
          &[KeywordPartitionedBy],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_partitioned_by_property,
          ),
        ),
        (
          &[KeywordPartitionedByUnderscore],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_partitioned_by_property,
          ),
        ),
        (
          &[KeywordClusteredBy],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_clustered_by_property,
          ),
        ),
        (
          &[KeywordSortBy],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_table_property::<HiveDialect>(&TablePropertyConfig {
              node_kind: SortByProperty,
              prefix: &[KeywordSortBy],
              eq: PropertyEqMode::None,
              value: PropertyValueKind::ExpressionList,
            })
          }),
        ),
        (
          &[KeywordSortedBy],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_table_property::<HiveDialect>(&TablePropertyConfig {
              node_kind: SortByProperty,
              prefix: &[KeywordSortedBy],
              eq: PropertyEqMode::None,
              value: PropertyValueKind::ExpressionList,
            })
          }),
        ),
        (
          &[KeywordRowFormat],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_row_format_property,
          ),
        ),
        (
          &[KeywordInputformat],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_inputformat_property,
          ),
        ),
        (
          &[KeywordStored, KeywordAs],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_table_property::<HiveDialect>(&TablePropertyConfig {
              node_kind: StoredAsProperty,
              prefix: &[KeywordStored, KeywordAs],
              eq: PropertyEqMode::None,
              value: PropertyValueKind::Identifier,
            })
          }),
        ),
        (
          &[KeywordLocation],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_table_property::<HiveDialect>(&TablePropertyConfig {
              node_kind: LocationProperty,
              prefix: &[KeywordLocation],
              eq: PropertyEqMode::None,
              value: PropertyValueKind::Expression,
            })
          }),
        ),
        (
          &[KeywordTblproperties],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_table_property::<HiveDialect>(&TablePropertyConfig {
              node_kind: TablePropertiesProperty,
              prefix: &[KeywordTblproperties],
              eq: PropertyEqMode::None,
              value: PropertyValueKind::Expression,
            })
          }),
        ),
        (
          &[KeywordSkewed],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_skewed_by_property,
          ),
        ),
      ]),
    )
    // CREATE TABLE post-schema properties: Hive storage format handlers
    .with_create_table_post_schema_properties(SyntaxDispatchTable::from_entries(&[
      (
        &[KeywordComment],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<HiveDialect>(&TablePropertyConfig {
            node_kind: CommentProperty,
            prefix: &[KeywordComment],
            eq: PropertyEqMode::Optional,
            value: PropertyValueKind::Expression,
          })
        }),
      ),
      (
        &[KeywordPartitionBy],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_partitioned_by_property,
        ),
      ),
      (
        &[KeywordPartitionedBy],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_partitioned_by_property,
        ),
      ),
      (
        &[KeywordPartitionedByUnderscore],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_partitioned_by_property,
        ),
      ),
      (
        &[KeywordClusterBy],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<HiveDialect>(&TablePropertyConfig {
            node_kind: ClusterByProperty,
            prefix: &[KeywordClusterBy],
            eq: PropertyEqMode::None,
            value: PropertyValueKind::ExpressionList,
          })
        }),
      ),
      (
        &[KeywordSortBy],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<HiveDialect>(&TablePropertyConfig {
            node_kind: SortByProperty,
            prefix: &[KeywordSortBy],
            eq: PropertyEqMode::None,
            value: PropertyValueKind::ExpressionList,
          })
        }),
      ),
      (
        &[KeywordSortedBy],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<HiveDialect>(&TablePropertyConfig {
            node_kind: SortByProperty,
            prefix: &[KeywordSortedBy],
            eq: PropertyEqMode::None,
            value: PropertyValueKind::ExpressionList,
          })
        }),
      ),
      (
        &[KeywordRowFormat],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_row_format_property,
        ),
      ),
      (
        &[KeywordInputformat],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_inputformat_property,
        ),
      ),
      (
        &[KeywordStored, KeywordAs],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<HiveDialect>(&TablePropertyConfig {
            node_kind: StoredAsProperty,
            prefix: &[KeywordStored, KeywordAs],
            eq: PropertyEqMode::None,
            value: PropertyValueKind::Identifier,
          })
        }),
      ),
      (
        &[KeywordLocation],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<HiveDialect>(&TablePropertyConfig {
            node_kind: LocationProperty,
            prefix: &[KeywordLocation],
            eq: PropertyEqMode::None,
            value: PropertyValueKind::Expression,
          })
        }),
      ),
      (
        &[KeywordTblproperties],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<HiveDialect>(&TablePropertyConfig {
            node_kind: TablePropertiesProperty,
            prefix: &[KeywordTblproperties],
            eq: PropertyEqMode::None,
            value: PropertyValueKind::Expression,
          })
        }),
      ),
      (
        &[KeywordClusteredBy],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_clustered_by_property,
        ),
      ),
      (
        &[KeywordSkewed],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_skewed_by_property,
        ),
      ),
    ]))
    // CREATE TABLE post-body properties (after CTAS query)
    .with_create_table_post_body_properties(SyntaxDispatchTable::from_entries(&[
      (
        &[KeywordComment],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<HiveDialect>(&TablePropertyConfig {
            node_kind: CommentProperty,
            prefix: &[KeywordComment],
            eq: PropertyEqMode::Optional,
            value: PropertyValueKind::Expression,
          })
        }),
      ),
      (
        &[KeywordRowFormat],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_row_format_property,
        ),
      ),
      (
        &[KeywordInputformat],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_inputformat_property,
        ),
      ),
      (
        &[KeywordStored, KeywordAs],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<HiveDialect>(&TablePropertyConfig {
            node_kind: StoredAsProperty,
            prefix: &[KeywordStored, KeywordAs],
            eq: PropertyEqMode::None,
            value: PropertyValueKind::Identifier,
          })
        }),
      ),
      (
        &[KeywordLocation],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<HiveDialect>(&TablePropertyConfig {
            node_kind: LocationProperty,
            prefix: &[KeywordLocation],
            eq: PropertyEqMode::None,
            value: PropertyValueKind::Expression,
          })
        }),
      ),
      (
        &[KeywordTblproperties],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<HiveDialect>(&TablePropertyConfig {
            node_kind: TablePropertiesProperty,
            prefix: &[KeywordTblproperties],
            eq: PropertyEqMode::None,
            value: PropertyValueKind::Expression,
          })
        }),
      ),
    ]))
    // ALTER TABLE post-name actions
    .with_alter_table_actions(SyntaxDispatchTable::from_entries(&[
      (
        &[KeywordRename, KeywordTo],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_alter_table_rename::<HiveDialect>()
        }),
      ),
      (
        &[KeywordAdd, KeywordColumn],
        SyntaxDispatchEntry::handler(
          2,
          super::handlers::parse_alter_table_add_columns,
        ),
      ),
      (
        &[KeywordAdd, KeywordColumns],
        SyntaxDispatchEntry::handler(
          2,
          super::handlers::parse_alter_table_add_columns,
        ),
      ),
      (
        &[KeywordAdd],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_alter_table_add_partition,
        ),
      ),
      (
        &[KeywordDrop],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_alter_table_drop_partition,
        ),
      ),
      (
        &[KeywordChange],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_alter_table_change_column,
        ),
      ),
      (
        &[KeywordReplace],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_alter_table_replace_columns,
        ),
      ),
      (
        &[KeywordSet, KeywordTblproperties],
        SyntaxDispatchEntry::handler(
          2,
          super::handlers::parse_alter_table_set_tblproperties,
        ),
      ),
      (
        &[KeywordSet, KeywordLocation],
        SyntaxDispatchEntry::handler(
          2,
          super::handlers::parse_alter_table_set_location,
        ),
      ),
      (
        &[KeywordSet, KeywordFileformat],
        SyntaxDispatchEntry::handler(
          2,
          super::handlers::parse_alter_table_set_fileformat,
        ),
      ),
      (
        &[KeywordSet, KeywordSerde],
        SyntaxDispatchEntry::handler(
          2,
          super::handlers::parse_alter_table_set_serde,
        ),
      ),
      (
        &[KeywordSet, KeywordSerdeproperties],
        SyntaxDispatchEntry::handler(
          2,
          super::handlers::parse_alter_table_set_serdeproperties,
        ),
      ),
      (
        &[KeywordTouch],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_alter_table_touch,
        ),
      ),
      (
        &[KeywordArchive],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_alter_table_archive,
        ),
      ),
      (
        &[KeywordUnarchive],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_alter_table_archive,
        ),
      ),
      (
        &[KeywordEnable],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_alter_table_enable_disable,
        ),
      ),
      (
        &[KeywordDisable],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_alter_table_enable_disable,
        ),
      ),
      (
        &[KeywordCompact],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_alter_table_compact,
        ),
      ),
      (
        &[KeywordClusteredBy],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_clustered_by_property,
        ),
      ),
      (
        &[KeywordNot],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_alter_table_not_skewed,
        ),
      ),
      (
        &[KeywordExchange],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_alter_table_exchange_partition,
        ),
      ),
      // Hive ALTER TABLE t PARTITION (old) RENAME TO PARTITION (new)
      (
        &[KeywordPartition],
        SyntaxDispatchEntry::handler(1, |context| {
          context.builder.start_node();
          super::handlers::parse_partition_spec(context); // PARTITION (old_spec)
          context.eat_if::<HiveDialect>(KeywordRename);
          context.eat_if::<HiveDialect>(KeywordTo);
          super::handlers::parse_partition_spec(context); // PARTITION (new_spec)
          context.builder.finish_node(RenamePartitionClause);
        }),
      ),
      // Hive ALTER TABLE t SKEWED BY (cols) ON (vals) [STORED AS DIRECTORIES]
      (
        &[KeywordSkewed, KeywordBy],
        SyntaxDispatchEntry::handler(2, |context| {
          context.builder.start_node();
          context.eat_next_significant_token::<HiveDialect>(); // SKEWED
          context.eat_if::<HiveDialect>(KeywordBy);
          HiveDialect::parse_atom(context); // (col1, col2, ...)
          if context.eat_if::<HiveDialect>(KeywordOn) {
            HiveDialect::parse_atom(context); // (('v1', 'v2'), ...)
          }
          if context.eat_if::<HiveDialect>(KeywordStored) {
            context.eat_if::<HiveDialect>(KeywordAs);
            context.eat_if::<HiveDialect>(KeywordDirectories);
          }
          context.builder.finish_node(SkewedByProperty);
        }),
      ),
    ]))
    // Creatable objects
    .with_creatable_objects(SyntaxDispatchTable::from_entries(&[
      (
        &[KeywordTable],
        SyntaxDispatchEntry::handler(1, HiveDialect::parse_create_table),
      ),
      (
        &[KeywordView],
        SyntaxDispatchEntry::handler(1, HiveDialect::parse_create_view),
      ),
      (
        &[KeywordDatabase],
        SyntaxDispatchEntry::handler(1, HiveDialect::parse_create_database),
      ),
      (
        &[KeywordSchema],
        SyntaxDispatchEntry::handler(1, HiveDialect::parse_create_schema),
      ),
      (
        &[KeywordFunction],
        SyntaxDispatchEntry::handler(1, HiveDialect::parse_create_function),
      ),
      (
        &[KeywordTemporary, KeywordFunction],
        SyntaxDispatchEntry::handler(1, HiveDialect::parse_create_function),
      ),
      (
        &[KeywordIndex],
        SyntaxDispatchEntry::handler(1, HiveDialect::parse_create_index),
      ),
    ]))
    // Statements
    .with_statements(SyntaxDispatchTable::from_entries(&[
      // DDL
      (
        &[KeywordCreate],
        SyntaxDispatchEntry::handler(1, HiveDialect::parse_create),
      ),
      (
        &[KeywordAlter],
        SyntaxDispatchEntry::handler(1, HiveDialect::parse_alter),
      ),
      (
        &[KeywordDrop],
        SyntaxDispatchEntry::handler(1, HiveDialect::parse_drop),
      ),
      (
        &[KeywordTruncate],
        SyntaxDispatchEntry::handler(1, HiveDialect::parse_truncate),
      ),
      // DML
      (
        // INSERT OVERWRITE DIRECTORY '/path' SELECT ...: priority 2 beats bare INSERT priority 1
        &[KeywordInsert, KeywordOverwrite, KeywordDirectory],
        SyntaxDispatchEntry::handler(
          2,
          super::handlers::parse_insert_overwrite_directory,
        ),
      ),
      (
        &[KeywordInsert],
        SyntaxDispatchEntry::handler(1, HiveDialect::parse_insert),
      ),
      (
        &[KeywordUpdate],
        SyntaxDispatchEntry::handler(1, HiveDialect::parse_update),
      ),
      (
        &[KeywordDelete],
        SyntaxDispatchEntry::handler(1, HiveDialect::parse_delete),
      ),
      (
        &[KeywordMerge],
        SyntaxDispatchEntry::handler(1, HiveDialect::parse_merge),
      ),
      (
        &[KeywordWith],
        SyntaxDispatchEntry::handler(1, HiveDialect::parse_with_statement),
      ),
      (
        &[KeywordSelect],
        SyntaxDispatchEntry::handler(
          1,
          HiveDialect::parse_dml_query_statement,
        ),
      ),
      (
        // FROM table INSERT INTO t SELECT ...: multi-insert, priority 2 beats SELECT-first FROM priority 1
        &[KeywordFrom],
        SyntaxDispatchEntry::handler(
          2,
          super::handlers::parse_multi_insert_statement,
        ),
      ),
      (
        &[LParen],
        SyntaxDispatchEntry::handler(
          1,
          HiveDialect::parse_dml_query_statement,
        ),
      ),
      // TCL
      (
        &[KeywordBegin],
        SyntaxDispatchEntry::handler(1, HiveDialect::parse_begin),
      ),
      (
        &[KeywordCommit],
        SyntaxDispatchEntry::handler(1, HiveDialect::parse_commit),
      ),
      (
        &[KeywordRollback],
        SyntaxDispatchEntry::handler(1, HiveDialect::parse_rollback),
      ),
      // Commands
      (
        &[KeywordUse],
        SyntaxDispatchEntry::handler(1, HiveDialect::parse_use_statement),
      ),
      (
        &[KeywordShow],
        SyntaxDispatchEntry::handler(1, HiveDialect::parse_show_statement),
      ),
      (
        &[KeywordDescribe],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_hive_describe_statement,
        ),
      ),
      (
        &[KeywordDesc],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_hive_describe_statement,
        ),
      ),
      (
        &[KeywordAnalyze],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_analyze_statement,
        ),
      ),
      (
        &[KeywordExplain],
        SyntaxDispatchEntry::handler(1, HiveDialect::parse_explain),
      ),
      (
        &[KeywordValues],
        SyntaxDispatchEntry::handler(
          1,
          HiveDialect::parse_dml_query_statement,
        ),
      ),
      (
        &[KeywordLoad],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_load_data_statement,
        ),
      ),
      (
        &[KeywordMsck],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_msck_repair_statement,
        ),
      ),
      (
        &[KeywordSet],
        SyntaxDispatchEntry::handler(1, HiveDialect::parse_set_statement),
      ),
      (
        &[KeywordLock],
        SyntaxDispatchEntry::handler(1, HiveDialect::parse_lock_statement),
      ),
      (
        &[KeywordGrant],
        SyntaxDispatchEntry::handler(1, HiveDialect::parse_grant),
      ),
      (
        &[KeywordRevoke],
        SyntaxDispatchEntry::handler(1, HiveDialect::parse_revoke),
      ),
      (
        &[KeywordAdd],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_add_resource_statement,
        ),
      ),
      (
        &[KeywordDfs],
        SyntaxDispatchEntry::handler(1, super::handlers::parse_dfs_statement),
      ),
      (
        &[KeywordExport],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_export_table_statement,
        ),
      ),
      (
        &[KeywordImport],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_import_table_statement,
        ),
      ),
      // Hive-specific admin commands
      (
        &[KeywordReload, KeywordFunction],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_reload_function_statement,
        ),
      ),
    ]))
    // CTE modifiers
    .with_cte_modifiers(SyntaxDispatchTable::from_entries(&[
      (
        &[KeywordMaterialized],
        SyntaxDispatchEntry::handler(10, |context| {
          context.parse_materialized_clause::<HiveDialect>()
        }),
      ),
      (
        &[KeywordNot, KeywordMaterialized],
        SyntaxDispatchEntry::handler(10, |context| {
          context.parse_materialized_clause::<HiveDialect>()
        }),
      ),
    ]))
    // EXPLAIN EXTENDED / EXPLAIN DEPENDENCY / EXPLAIN FORMATTED / EXPLAIN AUTHORIZATION
    .with_explain_prefix_modifiers(base.explain_prefix_modifiers.extend(&[
      (
        &[KeywordExtended],
        SyntaxDispatchEntry::keyword(10),
      ),
      (
        &[KeywordFormatted],
        SyntaxDispatchEntry::keyword(10),
      ),
      (
        &[KeywordDependency],
        SyntaxDispatchEntry::keyword(10),
      ),
      (
        &[KeywordAuthorization],
        SyntaxDispatchEntry::keyword(10),
      ),
    ]))
    // DESCRIBE FORMATTED / DESCRIBE EXTENDED
    .with_describe_prefix_modifiers(base.describe_prefix_modifiers.extend(&[
      (
        &[KeywordFormatted],
        SyntaxDispatchEntry::keyword(10),
      ),
      (
        &[KeywordExtended],
        SyntaxDispatchEntry::keyword(10),
      ),
    ]))
    // DROP TABLE ... PURGE
    .with_drop_post_name_properties(
      base.drop_post_name_properties.extend(&[(
        &[KeywordPurge],
        SyntaxDispatchEntry::keyword(10),
      )]),
    )
    // TRUNCATE TABLE ... PARTITION (...) [FORCE]
    .with_truncate_post_name_properties(
      base.truncate_post_name_properties.extend(&[
        (
          &[KeywordPartition],
          SyntaxDispatchEntry::handler(10, |context| {
            super::handlers::parse_partition_spec(context);
          }),
        ),
        (
          &[KeywordForce],
          SyntaxDispatchEntry::keyword(10),
        ),
      ]),
    )
    // INSERT INTO t PARTITION (...) SELECT
    .with_insert_pre_body_clauses(base.insert_pre_body_clauses.extend(&[(
      &[KeywordPartition],
      SyntaxDispatchEntry::handler(10, |context| {
        super::handlers::parse_partition_spec(context);
      }),
    )]))
    // Hive CREATE [TEMPORARY] FUNCTION: allow OR REPLACE and TEMPORARY as prefix modifiers
    .with_create_routine_prefix_modifiers(
      base.create_routine_prefix_modifiers.extend(&[(
        &[KeywordTemporary],
        SyntaxDispatchEntry::keyword(1),
      )]),
    )
    // CREATE FUNCTION ... USING JAR|FILE|ARCHIVE 'resource'
    .with_create_function_properties(
      base.create_function_properties.extend(&[(
        &[KeywordUsing],
        SyntaxDispatchEntry::handler(
          30,
          super::handlers::parse_create_function_using_resources,
        ),
      )]),
    )
    // DROP TEMPORARY FUNCTION name
    .with_drop_objects(base.drop_objects.extend(&[(
      &[KeywordTemporary, KeywordFunction],
      SyntaxDispatchEntry::handler(1, |context| {
        context.parse_drop_object::<HiveDialect>(&ObjectHandlerConfig {
          prefix: &[KeywordTemporary, KeywordFunction],
          node_kind: OreqlSyntaxKind::DropFunctionStatement,
          target_kind: ObjectTargetKind::Function,
        })
      }),
    )]))
    // GROUP BY col WITH ROLLUP / GROUP BY col WITH CUBE (Hive-specific postfix forms)
    .with_group_by_post_items(SyntaxDispatchTable::from_entries(&[
      (
        &[KeywordWith, KeywordRollup],
        SyntaxDispatchEntry::keyword(1),
      ),
      (
        &[KeywordWith, KeywordCube],
        SyntaxDispatchEntry::keyword(1),
      ),
    ]))
    .with_table_alias_tokens(
      base.table_alias_tokens
        - KeywordDistributeBy
        - KeywordSortBy
        - KeywordClusterBy
        - KeywordLateralView
        - KeywordPartition,
    )
    // Hive CREATE DATABASE extras: COMMENT, LOCATION, MANAGEDLOCATION, WITH DBPROPERTIES
    .extend_create_database_properties(&[
      (
        &[KeywordManagedlocation],
        SyntaxDispatchEntry::handler(1, |context| {
          context.parse_table_property::<HiveDialect>(&TablePropertyConfig {
            node_kind: LocationProperty,
            prefix: &[KeywordManagedlocation],
            eq: PropertyEqMode::None,
            value: PropertyValueKind::Expression,
          })
        }),
      ),
      (
        &[KeywordWith, KeywordDbproperties],
        SyntaxDispatchEntry::handler(2, |context| {
          context.eat_next_significant_token::<HiveDialect>(); // WITH
          context.parse_table_property::<HiveDialect>(&TablePropertyConfig {
            node_kind: TablePropertiesProperty,
            prefix: &[KeywordDbproperties],
            eq: PropertyEqMode::None,
            value: PropertyValueKind::Expression,
          })
        }),
      ),
    ])
    // Hive ALTER VIEW v AS SELECT ... (redefine the view query)
    // Hive ALTER VIEW / ALTER DATABASE SET actions
    .extend_alter_object_actions(&[
      (
        &[KeywordAs],
        SyntaxDispatchEntry::handler(1, |context| {
          context.eat_next_significant_token::<HiveDialect>(); // AS
          HiveDialect::parse_dml_query_statement(context);
        }),
      ),
      (
        &[KeywordSet, KeywordTblproperties],
        SyntaxDispatchEntry::handler(
          2,
          super::handlers::parse_alter_table_set_tblproperties,
        ),
      ),
      // Hive ALTER DATABASE d SET DBPROPERTIES ('key'='val')
      (
        &[KeywordSet, KeywordDbproperties],
        SyntaxDispatchEntry::handler(2, |context| {
          context.builder.start_node();
          context.eat_next_significant_token::<HiveDialect>(); // SET
          context.eat_if::<HiveDialect>(KeywordDbproperties);
          HiveDialect::parse_atom(context); // ('key'='val', ...)
          context.builder.finish_node(AlterSetTblpropertiesClause);
        }),
      ),
      // Hive ALTER DATABASE d SET LOCATION '/path'
      (
        &[KeywordSet, KeywordLocation],
        SyntaxDispatchEntry::handler(
          2,
          super::handlers::parse_alter_table_set_location,
        ),
      ),
      // Hive ALTER DATABASE d SET MANAGEDLOCATION '/managed'
      (
        &[KeywordSet, KeywordManagedlocation],
        SyntaxDispatchEntry::handler(2, |context| {
          context.builder.start_node();
          context.eat_next_significant_token::<HiveDialect>(); // SET
          context.eat_if::<HiveDialect>(KeywordManagedlocation);
          HiveDialect::parse_expression(context);
          context.builder.finish_node(AlterSetLocationClause);
        }),
      ),
      // Hive ALTER DATABASE d SET OWNER USER|ROLE|GROUP name
      (
        &[KeywordSet, KeywordOwner],
        SyntaxDispatchEntry::handler(2, |context| {
          context.builder.start_node();
          context.eat_next_significant_token::<HiveDialect>(); // SET
          context.eat_if::<HiveDialect>(KeywordOwner);
          // USER | ROLE | GROUP (optional role type keyword)
          context.eat_next_significant_token::<HiveDialect>();
          HiveDialect::parse_identifier(context);
          context.builder.finish_node(AlterOwnerToClause);
        }),
      ),
    ])
    .build()
});
