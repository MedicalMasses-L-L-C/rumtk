use rumtk_core::base::RUMString;
use rumtk_core::serde::{RUMDeJson, RUMSerJson};
use rumtk_core::types::RUMHashMap;

/// One coded value from an HL7 v2 coded-content table.
#[derive(RUMSerJson, Debug, PartialEq, Eq)]
pub struct V2StaticTableRow {
    pub value: &'static str,
    pub display_name: &'static str,
    pub definition: &'static str,
    pub comment_usage_note: &'static str,
    pub status: &'static str,
}

/// One coded value from an HL7 v2 coded-content table.
#[derive(RUMSerJson, RUMDeJson, Debug, PartialEq, Eq)]
pub struct V2DynamicTableRow {
    pub value: RUMString,
    pub display_name: RUMString,
    pub definition: RUMString,
    pub comment_usage_note: RUMString,
    pub status: RUMString,
}

/// Metadata describing an HL7 v2 coded-content table.
#[derive(RUMSerJson, Debug, PartialEq, Eq)]
pub struct V2StaticMetadataTable {
    pub table: usize,
    pub description: &'static str,
    pub ttype: &'static str,
    pub steward: &'static str,
    pub where_used: &'static str,
    pub hl7_version: &'static str,
}

/// Metadata describing an HL7 v2 coded-content table.
#[derive(RUMSerJson, RUMDeJson, Debug, PartialEq, Eq)]
pub struct V2DynamicMetadataTable {
    pub table: usize,
    pub description: RUMString,
    pub ttype: RUMString,
    pub steward: RUMString,
    pub where_used: RUMString,
    pub hl7_version: RUMString,
}

/// An HL7 v2 coded-content table.
#[derive(RUMSerJson, Debug, PartialEq, Eq)]
pub struct V2StaticTable {
    pub number: u16,
    pub metadata: &'static V2StaticMetadataTable,
    pub rows: phf::Map<&'static str, V2StaticTableRow>,
}

/// An HL7 v2 coded-content table.
#[derive(RUMSerJson, RUMDeJson, Debug, PartialEq, Eq)]
pub struct V2DynamicTable {
    pub number: u16,
    pub metadata: V2DynamicMetadataTable,
    pub rows: RUMHashMap<RUMString, V2DynamicTableRow>,
}

#[derive(RUMSerJson, Default, Debug, PartialEq, Eq)]
pub enum V2Table {
    Static(&'static V2StaticTable),
    Dynamic(V2DynamicTable),
    #[default]
    None
}
