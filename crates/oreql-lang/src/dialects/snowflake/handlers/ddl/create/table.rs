use crate::OreqlDiagnosticKind;
use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::SnowflakeDialect;

/// [Dispatch handler] Parse `MASKING POLICY name [USING (col1, col2)]` column constraint
#[inline]
pub fn parse_snowflake_masking_policy_constraint(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<SnowflakeDialect>(KeywordMasking));
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // MASKING
  context.expect::<SnowflakeDialect>(
    KeywordPolicy,
    OreqlDiagnosticKind::ExpectedToken { expected: "POLICY" },
  );
  SnowflakeDialect::parse_identifier(context); // policy name
  // Optional USING (col1, col2)
  if context.eat_if::<SnowflakeDialect>(KeywordUsing) {
    context.expect::<SnowflakeDialect>(
      LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    SnowflakeDialect::parse_identifier(context);
    while context.eat_if::<SnowflakeDialect>(Comma) {
      SnowflakeDialect::parse_identifier(context);
    }
    context.expect::<SnowflakeDialect>(
      RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
  }
  context.builder.finish_node(MaskingPolicyConstraint);
}

/// [Dispatch handler] Parse `PROJECTION POLICY name` column constraint
#[inline]
pub fn parse_snowflake_projection_policy_constraint(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<SnowflakeDialect>(KeywordProjection));
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // PROJECTION
  context.expect::<SnowflakeDialect>(
    KeywordPolicy,
    OreqlDiagnosticKind::ExpectedToken { expected: "POLICY" },
  );
  SnowflakeDialect::parse_identifier(context); // policy name
  context.builder.finish_node(ProjectionPolicyConstraint);
}

/// [Dispatch handler] Parse `TAG (name = 'value', ...)` column constraint
#[inline]
pub fn parse_snowflake_tag_constraint(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<SnowflakeDialect>(KeywordTag));
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // TAG
  context.expect::<SnowflakeDialect>(
    LParen,
    OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  // name = 'value' pairs
  SnowflakeDialect::parse_identifier(context);
  context.expect::<SnowflakeDialect>(
    Eq,
    OreqlDiagnosticKind::ExpectedToken { expected: "=" },
  );
  SnowflakeDialect::parse_expression(context);
  while context.eat_if::<SnowflakeDialect>(Comma) {
    SnowflakeDialect::parse_identifier(context);
    context.expect::<SnowflakeDialect>(
      Eq,
      OreqlDiagnosticKind::ExpectedToken { expected: "=" },
    );
    SnowflakeDialect::parse_expression(context);
  }
  context.expect::<SnowflakeDialect>(
    RParen,
    OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context.builder.finish_node(TagConstraint);
}

/// [Dispatch handler] Parse `WITH CONTACT (purpose = contact_name)` table property (Snowflake)
#[inline]
pub fn parse_snowflake_with_contact_property(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<SnowflakeDialect>(KeywordWith));
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // WITH
  context.eat_next_significant_token::<SnowflakeDialect>(); // CONTACT
  context.expect::<SnowflakeDialect>(
    LParen,
    OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  SnowflakeDialect::parse_identifier(context);
  context.expect::<SnowflakeDialect>(
    Eq,
    OreqlDiagnosticKind::ExpectedToken { expected: "=" },
  );
  SnowflakeDialect::parse_identifier(context);
  while context.eat_if::<SnowflakeDialect>(Comma) {
    SnowflakeDialect::parse_identifier(context);
    context.expect::<SnowflakeDialect>(
      Eq,
      OreqlDiagnosticKind::ExpectedToken { expected: "=" },
    );
    SnowflakeDialect::parse_identifier(context);
  }
  context.expect::<SnowflakeDialect>(
    RParen,
    OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context.builder.finish_node(WithContactProperty);
}

/// [Dispatch handler] Parse `STORAGE LIFECYCLE POLICY name ON (col)` table property (Snowflake)
#[inline]
pub fn parse_snowflake_storage_lifecycle_policy_property(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<SnowflakeDialect>(Identifier));
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // STORAGE
  context.eat_next_significant_token::<SnowflakeDialect>(); // LIFECYCLE
  context.expect::<SnowflakeDialect>(
    KeywordPolicy,
    OreqlDiagnosticKind::ExpectedToken { expected: "POLICY" },
  );
  SnowflakeDialect::parse_identifier(context); // policy name
  if context.eat_if::<SnowflakeDialect>(KeywordOn) {
    context.expect::<SnowflakeDialect>(
      LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    SnowflakeDialect::parse_identifier(context);
    while context.eat_if::<SnowflakeDialect>(Comma) {
      SnowflakeDialect::parse_identifier(context);
    }
    context.expect::<SnowflakeDialect>(
      RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
  }
  context.builder.finish_node(StorageLifecyclePolicyProperty);
}

/// [Dispatch handler] Parse `COPY = (COMMENTS, TAGS, GRANTS)` table property (Snowflake selective metadata copy)
#[inline]
pub fn parse_snowflake_copy_metadata(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<SnowflakeDialect>(KeywordCopy));
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // COPY
  context.eat_if::<SnowflakeDialect>(Eq); // optional =
  context.expect::<SnowflakeDialect>(
    LParen,
    OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  // Consume list of COMMENTS, TAGS, GRANTS (all tokenize as Identifier or keyword)
  if !context.is_at_significant_kind::<SnowflakeDialect>(RParen) {
    context.eat_next_significant_token::<SnowflakeDialect>(); // first item
    while context.eat_if::<SnowflakeDialect>(Comma) {
      context.eat_next_significant_token::<SnowflakeDialect>(); // next item
    }
  }
  context.expect::<SnowflakeDialect>(
    RParen,
    OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context.builder.finish_node(CopyMetadataProperty);
}

/// [Dispatch handler] Parse `FROM BACKUP SET name IDENTIFIER 'id'` or `FROM ARCHIVE OF name` table copy clause
#[inline]
pub fn parse_snowflake_create_table_from(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<SnowflakeDialect>(KeywordFrom));
  // Check if the token AFTER FROM is BACKUP or ARCHIVE: if so, parse as TableCopyClause
  let next = context.peek_nth_significant_token::<SnowflakeDialect>(1);
  if next.kind == Identifier {
    let start = next.string.start_byte_offset as usize;
    let end = next.string.end_byte_offset as usize;
    let text = &context.source_bytes()[start..end];
    if text.eq_ignore_ascii_case(b"BACKUP") || text.eq_ignore_ascii_case(b"ARCHIVE") {
      context.builder.start_node();
      context.eat_next_significant_token::<SnowflakeDialect>(); // FROM
      context.eat_next_significant_token::<SnowflakeDialect>(); // BACKUP / ARCHIVE
      // BACKUP SET name  or  ARCHIVE OF name
      match context.next_significant_kind::<SnowflakeDialect>() {
        KeywordSet => {
          context.eat_next_significant_token::<SnowflakeDialect>(); // SET
          SnowflakeDialect::parse_name_reference(context); // backup_set name
        }
        Identifier => {
          // OF for ARCHIVE OF
          context.eat_next_significant_token::<SnowflakeDialect>(); // OF
          SnowflakeDialect::parse_name_reference(context); // source name
        }
        _ => {
          SnowflakeDialect::parse_name_reference(context);
        }
      }
      context
        .builder
        .finish_node(crate::OreqlSyntaxKind::TableCopyClause);
      return;
    }
  }
  // Otherwise fall through to DML query statement (FROM SELECT ...)
  SnowflakeDialect::parse_dml_query_statement(context);
}

/// [Dispatch handler] Parse `AGGREGATION POLICY name` or `JOIN POLICY name` table property (Snowflake)
/// Dispatched via `Identifier POLICY` or `JOIN POLICY` prefix
#[inline]
pub fn parse_snowflake_policy_property(
  context: &mut ParserContext<'_>,
  node_kind: crate::OreqlSyntaxKind,
) {
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // AGGREGATION / JOIN
  context.expect::<SnowflakeDialect>(
    KeywordPolicy,
    OreqlDiagnosticKind::ExpectedToken { expected: "POLICY" },
  );
  SnowflakeDialect::parse_identifier(context); // policy name
  context.builder.finish_node(node_kind);
}

/// [Dispatch handler] Parse `COPY TAGS` table property (Snowflake)
#[inline]
pub fn parse_snowflake_copy_tags(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<SnowflakeDialect>(KeywordCopy));
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // COPY
  context.eat_next_significant_token::<SnowflakeDialect>(); // TAGS
  context.builder.finish_node(CopyTagsProperty);
}

/// [Dispatch handler] Parse `WITH ROW ACCESS POLICY name ON (cols)` table property (Snowflake)
#[inline]
pub fn parse_snowflake_row_access_policy(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<SnowflakeDialect>(KeywordWith));
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // WITH
  context.eat_next_significant_token::<SnowflakeDialect>(); // ROW
  context.eat_next_significant_token::<SnowflakeDialect>(); // ACCESS
  context.eat_next_significant_token::<SnowflakeDialect>(); // POLICY
  SnowflakeDialect::parse_identifier(context); // policy name
  context.expect::<SnowflakeDialect>(
    KeywordOn,
    OreqlDiagnosticKind::ExpectedToken { expected: "ON" },
  );
  context.expect::<SnowflakeDialect>(
    LParen,
    OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  SnowflakeDialect::parse_identifier(context);
  while context.eat_if::<SnowflakeDialect>(Comma) {
    SnowflakeDialect::parse_identifier(context);
  }
  context.expect::<SnowflakeDialect>(
    RParen,
    OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context.builder.finish_node(RowAccessPolicyProperty);
}
