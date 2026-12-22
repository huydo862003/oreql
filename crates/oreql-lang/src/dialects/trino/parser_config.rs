use std::sync::LazyLock;

use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, DialectParserConfig};
use crate::dialects::TrinoDialect;
use crate::types::SyntaxDispatchEntry;

pub static TRINO_PARSER_CONFIG: LazyLock<DialectParserConfig<TrinoDialect>> = LazyLock::new(|| {
  let base = DialectParserConfig::<TrinoDialect>::default();
  DialectParserConfig::builder()
    // Trino: ROW(field_name TYPE, ...) and FUNCTION(type, ...) -> return_type
    .with_allow_space_separated_struct_fields(true)
    .with_data_type_keywords(base.data_type_keywords | KeywordRow | KeywordFunction)
    // Trino: FUNCTION(T, ...) -> R: arrow return type as a data type postfix
    .with_data_type_postfix_modifiers(
      base.data_type_postfix_modifiers.extend(&[(
        &[Arrow],
        SyntaxDispatchEntry::handler(1, |context| {
          context.eat_next_significant_token::<TrinoDialect>(); // ->
          TrinoDialect::parse_data_type(context);
        }),
      )]),
    )
    // Trino: ALTER TABLE t SET AUTHORIZATION USER|ROLE name
    //        ALTER TABLE t SET PROPERTIES (key = val)
    .with_alter_table_actions(base.alter_table_actions.extend(&[
      (
        &[KeywordSet, KeywordAuthorization],
        SyntaxDispatchEntry::handler(11, |context| {
          use crate::OreqlSyntaxKind::AlterSetAuthorizationClause;
          context.builder.start_node();
          context.eat_next_significant_token::<TrinoDialect>(); // SET
          context.eat_next_significant_token::<TrinoDialect>(); // AUTHORIZATION
          // optionally eat USER or ROLE
          let next = context.next_significant_kind::<TrinoDialect>();
          if matches!(next, KeywordUser | KeywordRole) {
            context.eat_next_significant_token::<TrinoDialect>();
          }
          TrinoDialect::parse_identifier(context);
          context.builder.finish_node(AlterSetAuthorizationClause);
        }),
      ),
      (
        &[KeywordSet, KeywordProperties],
        SyntaxDispatchEntry::handler(11, |context| {
          use crate::OreqlSyntaxKind::AlterSetPropertiesClause;
          context.builder.start_node();
          context.eat_next_significant_token::<TrinoDialect>(); // SET
          context.eat_next_significant_token::<TrinoDialect>(); // PROPERTIES
          context.parse_parenthesized_key_value_options::<TrinoDialect>();
          context.builder.finish_node(AlterSetPropertiesClause);
        }),
      ),
    ]))
    // Trino: CREATE FUNCTION f(...) RETURNS type RETURN expr (SQL inline UDF)
    .with_create_function_properties(
      base.create_function_properties.extend(&[(
        &[KeywordReturn],
        SyntaxDispatchEntry::handler(30, TrinoDialect::parse_return_statement),
      )]),
    )
    // Trino: CREATE VIEW v SECURITY DEFINER|INVOKER AS SELECT
    //        CREATE VIEW v COMMENT 'text' AS SELECT
    .with_create_view_post_name_properties(
      base.create_view_post_name_properties.extend(&[
        (
          &[KeywordSecurity, KeywordDefiner],
          SyntaxDispatchEntry::keyword(5),
        ),
        (
          &[KeywordSecurity, KeywordInvoker],
          SyntaxDispatchEntry::keyword(5),
        ),
      ]),
    )
    // Trino: ALTER VIEW v SET AUTHORIZATION USER|ROLE name
    //        ALTER SCHEMA s SET AUTHORIZATION USER|ROLE name
    .with_alter_object_actions(base.alter_object_actions.extend(&[(
      &[KeywordSet, KeywordAuthorization],
      SyntaxDispatchEntry::handler(3, |context| {
        use crate::OreqlSyntaxKind::AlterSetAuthorizationClause;
        context.builder.start_node();
        context.eat_next_significant_token::<TrinoDialect>(); // SET
        context.eat_next_significant_token::<TrinoDialect>(); // AUTHORIZATION
        let next = context.next_significant_kind::<TrinoDialect>();
        if matches!(next, KeywordUser | KeywordRole) {
          context.eat_next_significant_token::<TrinoDialect>();
        }
        TrinoDialect::parse_identifier(context);
        context.builder.finish_node(AlterSetAuthorizationClause);
      }),
    )]))
    // Trino: column WITH (property = val): column-level properties
    .extend_column_constraints(&[(
      &[KeywordWith, LParen],
      SyntaxDispatchEntry::handler(1, |context| {
        use crate::OreqlSyntaxKind::ColumnWithPropertiesConstraint;
        context.builder.start_node();
        context.eat_next_significant_token::<TrinoDialect>(); // WITH
        context.parse_parenthesized_key_value_options::<TrinoDialect>();
        context.builder.finish_node(ColumnWithPropertiesConstraint);
      }),
    )])
    // Trino: RESET SESSION property: reset a session property to its default
    .with_statements(base.statements.extend(&[
      (
        // Trino `WITH FUNCTION f(params) RETURNS type RETURN body SELECT ...` inline function
        &[KeywordWith, KeywordFunction],
        SyntaxDispatchEntry::handler(5, super::handlers::parse_trino_with_function_statement),
      ),
      (
        // Trino INSERT INTO t @ branch SELECT ... (Iceberg branch syntax)
        &[KeywordInsert],
        SyntaxDispatchEntry::handler(2, super::handlers::parse_insert),
      ),
      (
        &[KeywordReset, KeywordSession],
        SyntaxDispatchEntry::handler(2, |context| {
          context.builder.start_node();
          context.eat_next_significant_token::<TrinoDialect>(); // RESET
          context.eat_next_significant_token::<TrinoDialect>(); // SESSION
          if !context.is_at_statement_end::<TrinoDialect>() {
            TrinoDialect::parse_name_reference(context);
          }
          context.builder.finish_node(ResetStatement);
        }),
      ),
    ]))
    // Trino ROW(...) and FUNCTION(...)->T have custom type parsing
    .with_data_type_handler(Some(super::handlers::parse_data_type))
    .with_data_type_parameters_handler(Some(
      super::handlers::parse_data_type_parameters,
    ))
    .build()
});
