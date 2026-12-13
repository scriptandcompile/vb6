//! Style builder for Shape controls.
//!
//! Maps Shape properties to [`LayoutStyle`]:
//! - `back_color` + `back_style` → `background_color`
//! - `border_color` → `border` color
//! - `border_width` → `border_width`
//! - `fill_color` → `fill_color`
//! - `shape` → `border_radius` (for rounded shapes)

use super::super::LayoutConfig;
use super::super::color::color_to_css;
use super::super::model::style::{LayoutStyle, draw_style_to_css_border_style};
use vb6parse::language::{BackStyle, DrawStyle, Shape, ShapeProperties};

/// Build CSS style for a Shape control.
pub fn build_shape_style(props: &ShapeProperties, _config: &LayoutConfig) -> LayoutStyle {
    let mut style = LayoutStyle {
        background_color: match props.back_style {
            BackStyle::Transparent => None,
            BackStyle::Opaque => Some(color_to_css(&props.back_color)),
        },
        border: Some(format!(
            "{}px solid {}",
            props.border_width,
            color_to_css(&props.border_color).to_css_string()
        )),
        border_style: draw_style_to_css_border_style(props.border_style),
        fill_color: match props.fill_style {
            DrawStyle::Transparent => None,
            _ => Some(color_to_css(&props.fill_color)),
        },
        border_radius: match props.shape {
            Shape::RoundedRectangle | Shape::RoundSquare => Some(props.border_width as f32),
            // Oval stretches an ellipse to the box: `border-radius: 50%` is exact.
            // Circle is aspect-locked to a true circle, diameter `min(w, h)`
            // centered in the box; NEG_INFINITY marks that sentinel and the
            // renderer narrows the CSS box to the centered square.
            Shape::Oval => Some(f32::INFINITY),
            Shape::Circle => Some(f32::NEG_INFINITY),
            _ => None,
        },
        ..LayoutStyle::default()
    };
    style.border_width = Some(props.border_width as f32);

    // Diff against VB6 system defaults — set matching fields to None
    let defaults = LayoutStyle::default_shape(_config);
    style.diff_against(&defaults);

    style
}

#[cfg(test)]
mod tests {
    use super::super::super::model::style::CssColor;
    use super::*;
    use vb6parse::language::Color;

    fn test_config() -> LayoutConfig {
        LayoutConfig {
            dpi: 96,
            ..Default::default()
        }
    }

    #[test]
    fn rectangle_shape() {
        let props = ShapeProperties {
            shape: Shape::Rectangle,
            ..Default::default()
        };
        let config = test_config();
        let style = build_shape_style(&props, &config);
        // Matches a bare Shape (VB6 defaults) → zeroed, class CSS renders it
        assert!(style.border_radius.is_none());
        assert!(style.border.is_none());
    }

    #[test]
    fn rectangle_shape_non_default_preserves_border() {
        let props = ShapeProperties {
            shape: Shape::Rectangle,
            border_width: 5,
            ..Default::default()
        };
        let config = test_config();
        let style = build_shape_style(&props, &config);
        // Border width differs from the bare Shape → kept for inline CSS
        assert_eq!(style.border.as_deref(), Some("5px solid ButtonText"));
        assert_eq!(style.border_width, Some(5.0));
        assert!(style.border_radius.is_none());
    }

    #[test]
    fn rounded_rectangle_has_border_radius() {
        let props = ShapeProperties {
            shape: Shape::RoundedRectangle,
            border_width: 5,
            ..Default::default()
        };
        let config = test_config();
        let style = build_shape_style(&props, &config);
        // Bare Shape is a sharp Rectangle → the radius differs and is kept
        assert_eq!(style.border_radius, Some(5.0));
    }

    #[test]
    fn rounded_rectangle_default_width_has_small_radius() {
        let props = ShapeProperties {
            shape: Shape::RoundedRectangle,
            ..Default::default()
        };
        let config = test_config();
        let style = build_shape_style(&props, &config);
        assert_eq!(style.border_radius, Some(1.0));
    }

    #[test]
    fn oval_has_infinite_border_radius() {
        let props = ShapeProperties {
            shape: Shape::Oval,
            border_width: 3,
            ..Default::default()
        };
        let config = test_config();
        let style = build_shape_style(&props, &config);
        assert_eq!(style.border_radius, Some(f32::INFINITY));
        assert_eq!(style.border.as_deref(), Some("3px solid ButtonText"));
    }

    #[test]
    fn oval_default_width_has_infinite_border_radius() {
        let props = ShapeProperties {
            shape: Shape::Oval,
            ..Default::default()
        };
        let config = test_config();
        let style = build_shape_style(&props, &config);
        assert_eq!(style.border_radius, Some(f32::INFINITY));
    }

    #[test]
    fn circle_has_aspect_locked_sentinel_radius() {
        let props = ShapeProperties {
            shape: Shape::Circle,
            border_width: 3,
            ..Default::default()
        };
        let config = test_config();
        let style = build_shape_style(&props, &config);
        // Circle is a true circle of diameter min(w,h), centered — a
        // NEG_INFINITY sentinel tells the renderer to narrow the CSS box.
        assert_eq!(style.border_radius, Some(f32::NEG_INFINITY));
        assert_eq!(style.border.as_deref(), Some("3px solid ButtonText"));
    }

    #[test]
    fn circle_default_width_has_aspect_locked_sentinel_radius() {
        let props = ShapeProperties {
            shape: Shape::Circle,
            ..Default::default()
        };
        let config = test_config();
        let style = build_shape_style(&props, &config);
        assert_eq!(style.border_radius, Some(f32::NEG_INFINITY));
    }

    #[test]
    fn transparent_back_style() {
        let props = ShapeProperties {
            back_style: BackStyle::Transparent,
            ..Default::default()
        };
        let config = test_config();
        let style = build_shape_style(&props, &config);
        assert_eq!(style.background_color, None);
    }

    #[test]
    fn opaque_back_style() {
        let props = ShapeProperties {
            back_style: BackStyle::Opaque,
            back_color: Color::RGB {
                red: 128,
                green: 128,
                blue: 128,
            },
            ..Default::default()
        };
        let config = test_config();
        let style = build_shape_style(&props, &config);
        // Bare Shape is Transparent-backed → Opaque must paint the fill
        assert_eq!(
            style.background_color,
            Some(CssColor::Rgb(128, 128, 128))
        );
    }

    #[test]
    fn border_width_applied() {
        let props = ShapeProperties {
            border_width: 3,
            border_color: Color::RGB {
                red: 128,
                green: 128,
                blue: 128,
            },
            ..Default::default()
        };
        let config = test_config();
        let style = build_shape_style(&props, &config);
        assert_eq!(style.border_width, Some(3.0));
        assert_eq!(style.border.as_deref(), Some("3px solid rgb(128, 128, 128)"));
    }

    #[test]
    fn border_color_applied() {
        let props = ShapeProperties {
            border_color: Color::RGB {
                red: 255,
                green: 0,
                blue: 0,
            },
            ..Default::default()
        };
        let config = test_config();
        let style = build_shape_style(&props, &config);
        assert_eq!(style.border.as_deref(), Some("1px solid rgb(255, 0, 0)"));
    }

    #[test]
    fn border_color_default_zeroed() {
        let props = ShapeProperties::default();
        let config = test_config();
        let style = build_shape_style(&props, &config);
        // All defaults → zeroed
        assert!(style.border.is_none());
    }

    #[test]
    fn border_style_solid() {
        let props = ShapeProperties {
            border_style: DrawStyle::Solid,
            ..Default::default()
        };
        let config = test_config();
        let style = build_shape_style(&props, &config);
        // Solid is the VB6 default → zeroed by diff_against
        assert_eq!(style.border_style, None);
    }

    #[test]
    fn border_style_dash() {
        let props = ShapeProperties {
            border_style: DrawStyle::Dash,
            ..Default::default()
        };
        let config = test_config();
        let style = build_shape_style(&props, &config);
        assert_eq!(style.border_style.as_deref(), Some("dashed"));
    }

    #[test]
    fn border_style_dot() {
        let props = ShapeProperties {
            border_style: DrawStyle::Dot,
            ..Default::default()
        };
        let config = test_config();
        let style = build_shape_style(&props, &config);
        assert_eq!(style.border_style.as_deref(), Some("dotted"));
    }

    #[test]
    fn border_style_dashdot() {
        let props = ShapeProperties {
            border_style: DrawStyle::DashDot,
            ..Default::default()
        };
        let config = test_config();
        let style = build_shape_style(&props, &config);
        assert_eq!(style.border_style.as_deref(), Some("dashed"));
    }

    #[test]
    fn border_style_transparent() {
        let props = ShapeProperties {
            border_style: DrawStyle::Transparent,
            ..Default::default()
        };
        let config = test_config();
        let style = build_shape_style(&props, &config);
        assert_eq!(style.border_style.as_deref(), Some("none"));
    }

    #[test]
    fn border_style_default_is_solid() {
        let props = ShapeProperties::default();
        let config = test_config();
        let style = build_shape_style(&props, &config);
        // Default Solid border_style → zeroed by diff_against
        assert_eq!(style.border_style, None);
    }

    #[test]
    fn fill_style_transparent_clears_fill_color() {
        let props = ShapeProperties {
            fill_color: Color::RGB {
                red: 255,
                green: 0,
                blue: 0,
            },
            fill_style: DrawStyle::Transparent,
            ..Default::default()
        };
        let config = test_config();
        let style = build_shape_style(&props, &config);
        assert_eq!(style.fill_color, None);
    }

    #[test]
    fn fill_style_opaque_uses_fill_color() {
        let props = ShapeProperties {
            fill_color: Color::RGB {
                red: 0,
                green: 255,
                blue: 0,
            },
            fill_style: DrawStyle::Solid,
            ..Default::default()
        };
        let config = test_config();
        let style = build_shape_style(&props, &config);
        // Bare Shape has a Transparent fill → the fill color must be kept
        assert_eq!(style.fill_color, Some(CssColor::Rgb(0, 255, 0)));
    }

    #[test]
    fn fill_style_default_zeroed() {
        let props = ShapeProperties::default();
        let config = test_config();
        let style = build_shape_style(&props, &config);
        // Default fill_style Transparent → fill_color is None and zeroed
        assert!(style.fill_color.is_none());
    }

    #[test]
    fn round_square_has_border_radius() {
        let props = ShapeProperties {
            shape: Shape::RoundSquare,
            border_width: 10,
            ..Default::default()
        };
        let config = test_config();
        let style = build_shape_style(&props, &config);
        assert_eq!(style.border_radius, Some(10.0));
    }

    #[test]
    fn round_square_default_has_small_radius() {
        let props = ShapeProperties {
            shape: Shape::RoundSquare,
            ..Default::default()
        };
        let config = test_config();
        let style = build_shape_style(&props, &config);
        // Default border_width=1 with RoundSquare → a small radius is kept
        assert_eq!(style.border_radius, Some(1.0));
    }
}
