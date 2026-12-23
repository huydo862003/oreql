use std::sync::LazyLock;

use crate::OreqlSyntaxKind;
use crate::base_dialect::DialectParserConfig;
use crate::dialects::DuckdbDialect;
use crate::types::{
  InfixOperator, PostfixOperator, PrefixOperator, SyntaxDispatchEntry, SyntaxDispatchTable,
  SyntaxKindMap, SyntaxKindSet,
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
      // Extend SELECT post-FROM clauses with USING SAMPLE
      // TABLESAMPLE is handled by the base table_expression_postfixes dispatch
      .with_select_post_from_clauses(base.select_post_from_clauses.extend(&[(
        &[
          OreqlSyntaxKind::KeywordUsing,
          OreqlSyntaxKind::KeywordSample,
        ],
        SyntaxDispatchEntry::handler(
          5,
          super::handlers::parse_using_sample_clause,
        ),
      )]))
      // Add DuckDB statements: ATTACH, DETACH, INSTALL, PIVOT, UNPIVOT
      .with_statements(base.statements.extend(&[
        (
          &[OreqlSyntaxKind::KeywordAttach],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_attach_statement,
          ),
        ),
        (
          &[OreqlSyntaxKind::KeywordDetach],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_detach_statement,
          ),
        ),
        (
          &[OreqlSyntaxKind::KeywordInstall],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_install_statement,
          ),
        ),
        (
          &[OreqlSyntaxKind::KeywordLoad],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_load_extension_statement,
          ),
        ),
        (
          &[OreqlSyntaxKind::KeywordCopy],
          SyntaxDispatchEntry::handler(1, super::handlers::parse_copy_statement),
        ),
        (
          &[OreqlSyntaxKind::KeywordPivot],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_pivot_statement,
          ),
        ),
        (
          &[OreqlSyntaxKind::KeywordUnpivot],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_unpivot_statement,
          ),
        ),
        (
          &[OreqlSyntaxKind::KeywordCheckpoint],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_checkpoint_statement,
          ),
        ),
        (
          &[OreqlSyntaxKind::KeywordReset],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_reset_statement,
          ),
        ),
        (
          &[
            OreqlSyntaxKind::KeywordExport,
            OreqlSyntaxKind::KeywordDatabase,
          ],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_export_database_statement,
          ),
        ),
        (
          &[
            OreqlSyntaxKind::KeywordImport,
            OreqlSyntaxKind::KeywordDatabase,
          ],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_import_database_statement,
          ),
        ),
      ]))
      // DuckDB CREATE TYPE: STRUCT(fields) and UNION(variants)
      .with_create_type_as_forms(base.create_type_as_forms.extend(&[
        (
          &[OreqlSyntaxKind::KeywordStruct],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_duckdb_create_type_as_struct,
          ),
        ),
        (
          &[OreqlSyntaxKind::KeywordUnion],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_duckdb_create_type_as_union,
          ),
        ),
      ]))
      // Add MACRO to creatable objects
      .with_creatable_objects(base.creatable_objects.extend(&[(
        &[OreqlSyntaxKind::KeywordMacro],
        SyntaxDispatchEntry::handler(1, super::handlers::parse_create_macro),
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
      // DuckDB CREATE SEQUENCE: START n (without WITH)
      .extend_create_sequence_properties(&[(
        &[OreqlSyntaxKind::KeywordStart],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_duckdb_sequence_start,
        ),
      )])
      // DuckDB ALTER TABLE/SCHEMA/SEQUENCE: OWNER TO role
      .extend_alter_table_actions(&[(
        &[OreqlSyntaxKind::KeywordOwner],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_duckdb_owner_to,
        ),
      )])
      .extend_alter_object_actions(&[(
        &[OreqlSyntaxKind::KeywordOwner],
        SyntaxDispatchEntry::handler(
          1,
          super::handlers::parse_duckdb_owner_to,
        ),
      )])
      // DuckDB GRANT ON ALL ... IN SCHEMA schema: schema-scoped batch grants
      .with_grant_target_kinds(SyntaxDispatchTable::from_entries(&[
        (
          &[OreqlSyntaxKind::KeywordTable],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[OreqlSyntaxKind::KeywordView],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[OreqlSyntaxKind::KeywordSequence],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[OreqlSyntaxKind::KeywordSchema],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_grant_schema_target::<DuckdbDialect>()
          }),
        ),
        (
          &[OreqlSyntaxKind::KeywordDatabase],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_grant_database_target::<DuckdbDialect>()
          }),
        ),
        (
          &[OreqlSyntaxKind::KeywordFunction],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_grant_function_target::<DuckdbDialect>()
          }),
        ),
        (
          &[OreqlSyntaxKind::KeywordProcedure],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_grant_function_target::<DuckdbDialect>()
          }),
        ),
        (
          &[OreqlSyntaxKind::KeywordType],
          SyntaxDispatchEntry::handler(1, |context| {
            context.parse_grant_type_target::<DuckdbDialect>()
          }),
        ),
        // `ON ALL TABLES IN SCHEMA schema` (TABLES -> KeywordTables, VIEWS -> KeywordView, etc.)
        (
          &[OreqlSyntaxKind::KeywordAll, OreqlSyntaxKind::KeywordTables],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_duckdb_grant_all_in_schema,
          ),
        ),
        (
          &[
            OreqlSyntaxKind::KeywordAll,
            OreqlSyntaxKind::KeywordSequence,
          ],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_duckdb_grant_all_in_schema,
          ),
        ),
        (
          &[OreqlSyntaxKind::KeywordAll, OreqlSyntaxKind::KeywordView],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_duckdb_grant_all_in_schema,
          ),
        ),
        (
          &[
            OreqlSyntaxKind::KeywordAll,
            OreqlSyntaxKind::KeywordFunction,
          ],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_duckdb_grant_all_in_schema,
          ),
        ),
        (
          &[
            OreqlSyntaxKind::KeywordAll,
            OreqlSyntaxKind::KeywordSequences,
          ],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_duckdb_grant_all_in_schema,
          ),
        ),
        (
          &[OreqlSyntaxKind::KeywordAll, OreqlSyntaxKind::KeywordViews],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_duckdb_grant_all_in_schema,
          ),
        ),
        (
          &[
            OreqlSyntaxKind::KeywordAll,
            OreqlSyntaxKind::KeywordFunctions,
          ],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_duckdb_grant_all_in_schema,
          ),
        ),
      ]))
      // DuckDB DROP MACRO [TABLE] name
      .with_drop_objects(base.drop_objects.extend(&[
        (
          &[OreqlSyntaxKind::KeywordMacro],
          SyntaxDispatchEntry::handler(
            1,
            super::handlers::parse_duckdb_drop_macro,
          ),
        ),
        (
          &[OreqlSyntaxKind::KeywordMacro, OreqlSyntaxKind::KeywordTable],
          SyntaxDispatchEntry::handler(
            2,
            super::handlers::parse_duckdb_drop_macro_table,
          ),
        ),
      ]))
      // ALTER USER/ROLE post-name: extends base (RENAME TO, IDENTIFIED BY) with DuckDB options
      .with_alter_user_properties(base.alter_user_properties.extend(&[
        (
          &[OreqlSyntaxKind::KeywordWith],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[OreqlSyntaxKind::Identifier],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[OreqlSyntaxKind::String],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[OreqlSyntaxKind::Number],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[OreqlSyntaxKind::KeywordNull],
          SyntaxDispatchEntry::keyword(1),
        ),
      ]))
      .with_alter_role_properties(base.alter_role_properties.extend(&[
        (
          &[OreqlSyntaxKind::KeywordWith],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[OreqlSyntaxKind::Identifier],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[OreqlSyntaxKind::String],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[OreqlSyntaxKind::Number],
          SyntaxDispatchEntry::keyword(1),
        ),
        (
          &[OreqlSyntaxKind::KeywordNull],
          SyntaxDispatchEntry::keyword(1),
        ),
      ]))
      .build()
  });
