use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::PostgresDialect;

/// [Dispatch handler] Parse `ALTER TYPE ... ADD VALUE 'str' [BEFORE|AFTER 'str']`
pub fn parse_postgres_type_add_value(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<PostgresDialect>(); // ADD
  context.eat_next_significant_token::<PostgresDialect>(); // VALUE
  PostgresDialect::parse_expression(context); // enum label string
  // Optional BEFORE or AFTER
  if matches!(
    context.next_significant_kind::<PostgresDialect>(),
    OreqlSyntaxKind::KeywordBefore | OreqlSyntaxKind::KeywordAfter
  ) {
    context.eat_next_significant_token::<PostgresDialect>(); // BEFORE or AFTER
    PostgresDialect::parse_expression(context); // neighbor label string
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterTypeAddValueClause);
}

/// [Dispatch handler] Parse `ALTER TYPE ... RENAME VALUE 'old' TO 'new'`
pub fn parse_postgres_type_rename_value(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<PostgresDialect>(); // RENAME
  context.eat_next_significant_token::<PostgresDialect>(); // VALUE
  PostgresDialect::parse_expression(context); // old label
  context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordTo);
  PostgresDialect::parse_expression(context); // new label
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterTypeRenameValueClause);
}

/// [Dispatch handler] Parse `ALTER TYPE ... ADD ATTRIBUTE name type [CASCADE|RESTRICT]`
pub fn parse_postgres_type_add_attribute(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<PostgresDialect>(); // ADD
  context.eat_next_significant_token::<PostgresDialect>(); // ATTRIBUTE (identifier)
  PostgresDialect::parse_identifier(context); // attribute name
  PostgresDialect::parse_data_type(context); // data type
  if matches!(
    context.next_significant_kind::<PostgresDialect>(),
    OreqlSyntaxKind::KeywordCascade | OreqlSyntaxKind::KeywordRestrict
  ) {
    context.parse_drop_behavior_clause::<PostgresDialect>();
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterTypeAddAttributeClause);
}

/// [Dispatch handler] Parse `ALTER TYPE ... DROP ATTRIBUTE [IF EXISTS] name [CASCADE|RESTRICT]`
pub fn parse_postgres_type_drop_attribute(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<PostgresDialect>(); // DROP
  context.eat_next_significant_token::<PostgresDialect>(); // ATTRIBUTE (identifier)
  if context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::KeywordIf) {
    context.parse_if_exists_clause::<PostgresDialect>();
  }
  PostgresDialect::parse_identifier(context); // attribute name
  if matches!(
    context.next_significant_kind::<PostgresDialect>(),
    OreqlSyntaxKind::KeywordCascade | OreqlSyntaxKind::KeywordRestrict
  ) {
    context.parse_drop_behavior_clause::<PostgresDialect>();
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterTypeDropAttributeClause);
}
