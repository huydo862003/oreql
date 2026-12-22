use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::RedshiftDialect;

/// [Dispatch handler] Parse `ALTER GROUP name { ADD USER | DROP USER | RENAME TO } ...`
pub fn parse_redshift_alter_group(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<RedshiftDialect>(OreqlSyntaxKind::KeywordGroupOf));
  context.eat_next_significant_token::<RedshiftDialect>(); // GROUP (KeywordGroupOf)
  RedshiftDialect::parse_name_reference(context);
  match context.next_significant_kind::<RedshiftDialect>() {
    OreqlSyntaxKind::KeywordAdd => {
      context.builder.start_node();
      context.eat_next_significant_token::<RedshiftDialect>(); // ADD
      context.eat_if::<RedshiftDialect>(OreqlSyntaxKind::KeywordUser);
      RedshiftDialect::parse_name_reference(context);
      context
        .builder
        .finish_node(OreqlSyntaxKind::AlterGroupAddUserClause);
    }
    OreqlSyntaxKind::KeywordDrop => {
      context.builder.start_node();
      context.eat_next_significant_token::<RedshiftDialect>(); // DROP
      context.eat_if::<RedshiftDialect>(OreqlSyntaxKind::KeywordUser);
      RedshiftDialect::parse_name_reference(context);
      context
        .builder
        .finish_node(OreqlSyntaxKind::AlterGroupDropUserClause);
    }
    OreqlSyntaxKind::KeywordRename => {
      context.builder.start_node();
      context.eat_next_significant_token::<RedshiftDialect>(); // RENAME
      context.eat_if::<RedshiftDialect>(OreqlSyntaxKind::KeywordTo);
      RedshiftDialect::parse_name_reference(context);
      context
        .builder
        .finish_node(OreqlSyntaxKind::AlterTableRenameClause);
    }
    _ => {}
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterGroupStatement);
}
