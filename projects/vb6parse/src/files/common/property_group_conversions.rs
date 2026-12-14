//! This module provides standard Rust trait implementations for converting between
//! `PropertyGroup` and other types.
//!
//! Uses `TryFrom` for fallible conversions from `PropertyGroup` and `From` for
//! infallible conversions to `PropertyGroup`.

use crate::files::common::PropertyGroup;
use crate::language::Font;

use std::collections::HashMap;

use either::Either;

/// Fallible conversion from `PropertyGroup` to `Font`
impl TryFrom<&PropertyGroup> for Font {
    type Error = String; // In a real implementation, you would likely want a more specific error type

    fn try_from(group: &PropertyGroup) -> Result<Self, Self::Error> {
        if !group.name.eq_ignore_ascii_case("Font") {
            return Err(format!(
                "Expected PropertyGroup name 'Font', found '{}'",
                group.name
            ));
        }

        // .frm text quotes the font name (`Name            =   "Verdana"`). The CST keeps
        // that quoting for source fidelity, so strip it to get the font name itself.
        let name = group
            .properties
            .get("Name")
            .and_then(|name| name.as_ref().left())
            .map(|name| name.trim().trim_matches('"'))
            .ok_or_else(|| "Missing 'Name' property".to_string())?;

        let size = group
            .properties
            .get("Size")
            .and_then(|v| v.as_ref().left())
            .ok_or_else(|| "Missing 'Size' property".to_string())?
            .parse::<f32>()
            .map_err(|_| "Invalid 'Size' property value".to_string())?;

        let charset = group
            .properties
            .get("Charset")
            .and_then(|v| v.as_ref().left())
            .ok_or_else(|| "Missing 'Charset' property".to_string())?
            .parse::<i32>()
            .map_err(|_| "Invalid 'Charset' property value".to_string())?;

        let weight = group
            .properties
            .get("Weight")
            .and_then(|v| v.as_ref().left())
            .ok_or_else(|| "Missing 'Weight' property".to_string())?
            .parse::<i32>()
            .map_err(|_| "Invalid 'Weight' property value".to_string())?;

        let underline = group
            .properties
            .get("Underline")
            .and_then(|v| v.as_ref().left())
            .ok_or_else(|| "Missing 'Underline' property".to_string())?;

        let italic = group
            .properties
            .get("Italic")
            .and_then(|v| v.as_ref().left())
            .ok_or_else(|| "Missing 'Italic' property".to_string())?;

        let strikethrough = group
            .properties
            .get("Strikethrough")
            .and_then(|v| v.as_ref().left())
            .ok_or_else(|| "Missing 'Strikethrough' property".to_string())?;

        Ok(Font {
            name: name.to_string(),
            size,
            charset,
            weight,
            underline: parse_vb6_bool(underline),
            italic: parse_vb6_bool(italic),
            strikethrough: parse_vb6_bool(strikethrough),
        })
    }
}

/// Infallible conversion from `Font` to `PropertyGroup`
impl From<&Font> for PropertyGroup {
    fn from(font: &Font) -> Self {
        let mut properties = HashMap::new();

        // Re-quote the name so the group serializes back as valid .frm text.
        properties.insert(
            "Name".to_string(),
            Either::Left(format!("\"{}\"", font.name)),
        );
        properties.insert("Size".to_string(), Either::Left(font.size.to_string()));
        properties.insert(
            "Charset".to_string(),
            Either::Left(font.charset.to_string()),
        );
        properties.insert("Weight".to_string(), Either::Left(font.weight.to_string()));
        properties.insert(
            "Underline".to_string(),
            Either::Left(if font.underline { "-1" } else { "0" }.to_string()),
        );
        properties.insert(
            "Italic".to_string(),
            Either::Left(if font.italic { "-1" } else { "0" }.to_string()),
        );
        properties.insert(
            "Strikethrough".to_string(),
            Either::Left(if font.strikethrough { "-1" } else { "0" }.to_string()),
        );

        PropertyGroup {
            name: "Font".to_string(),
            guid: None, // Font can have GUID in VB6, could extract if needed
            properties,
        }
    }
}

// Helper function
fn parse_vb6_bool(s: &str) -> bool {
    matches!(s, "-1" | "True" | "true")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn font_group(name: &str) -> PropertyGroup {
        let properties = [
            ("Name", name.to_string()),
            ("Size", "12.5".to_string()),
            ("Charset", "1".to_string()),
            ("Weight", "400".to_string()),
            ("Underline", "0".to_string()),
            ("Italic", "-1".to_string()),
            ("Strikethrough", "0".to_string()),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), Either::Left(v)))
        .collect();
        PropertyGroup {
            name: "Font".to_string(),
            guid: None,
            properties,
        }
    }

    #[test]
    fn font_name_drops_the_frm_quotes() {
        let font = Font::try_from(&font_group("\"MS Sans Serif\"")).unwrap();
        assert_eq!(font.name, "MS Sans Serif");
        assert!(font.italic);
    }

    #[test]
    fn font_name_round_trips_through_the_group() {
        let font = Font::try_from(&font_group("\"Verdana\"")).unwrap();
        let group = PropertyGroup::from(&font);
        let quoted = group.properties["Name"].as_ref().left().unwrap();
        assert_eq!(quoted, "\"Verdana\"");
        let back = Font::try_from(&group).unwrap();
        assert_eq!(back.name, font.name);
    }
}
