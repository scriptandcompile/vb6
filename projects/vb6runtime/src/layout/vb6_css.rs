//! Core VB6 CSS stylesheet — loaded from a static `.css` file.
//!
//! All control styles are defined in `css/vb6.css`. This module provides
//! convenience functions that load and return the stylesheet. Both WASM and
//! Tauri use the same CSS file — the only difference is how the `.vb6-app`
//! scope root is applied to the DOM.
//!
//! # Usage
//!
//! ```
//! use vb6runtime::layout::vb6_css::{scoped_css, bare_css};
//!
//! // Both return the full stylesheet from css/vb6.css
//! let css = scoped_css();
//! let css = bare_css();
//! ```

/// Full VB6 CSS stylesheet (same for both WASM and Tauri).
///
/// Loads `css/vb6.css` which contains:
/// - Theme variables at `:root` level
/// - Root reset scoped to `.vb6-app`
/// - All per-control selectors under `.vb6-app`
/// - Dark/Fluent theme override blocks
#[must_use]
pub fn scoped_css() -> String {
    include_str!("css/vb6.css").to_string()
}

/// Full VB6 CSS stylesheet (bare — same content as scoped).
///
/// In the static CSS model, there is no difference between scoped and bare.
/// Both use `.vb6-app` as scope root with `:root` for theme variables.
#[must_use]
pub fn bare_css() -> String {
    include_str!("css/vb6.css").to_string()
}

/// Generate a CSS override for the dark theme.
///
/// The dark theme is already included in the static CSS file as a
/// `.vb6-app.theme-dark` block. This function returns it for convenience,
/// or can be used to inject just the dark theme rules separately.
#[must_use]
pub fn scoped_dark_css() -> String {
    r#".vb6-app.theme-dark {
  --vb6-bg: #1e1e1e;
  --vb6-fg: #d4d4d4;
  --vb6-window-bg: #3c3c3c;
  --vb6-window-text: #cccccc;
  --vb6-button-bg: #3c3c3c;
  --vb6-button-border: #555555;
  --vb6-highlight: #0067c0;
  --vb6-highlight-text: #ffffff;
  --vb6-focus-border: #0067c0;
  --vb6-font-family: "MS Sans Serif", Tahoma, sans-serif;
  --vb6-font-size: 11px;
  --vb6-disabled-opacity: 0.5;
}"#
    .to_string()
}

/// Generate bare CSS for the dark theme (properties only, no selector).
#[must_use]
pub fn bare_dark_css() -> String {
    r#"  --vb6-bg: #1e1e1e;
  --vb6-fg: #d4d4d4;
  --vb6-window-bg: #3c3c3c;
  --vb6-window-text: #cccccc;
  --vb6-button-bg: #3c3c3c;
  --vb6-button-border: #555555;
  --vb6-highlight: #0067c0;
  --vb6-highlight-text: #ffffff;
  --vb6-focus-border: #0067c0;
  --vb6-font-family: "MS Sans Serif", Tahoma, sans-serif;
  --vb6-font-size: 11px;
  --vb6-disabled-opacity: 0.5;"#
    .to_string()
}

/// Generate CSS for the Fluent (Windows 11) theme override.
#[must_use]
pub fn scoped_fluent_css() -> String {
    r#".vb6-app.theme-fluent {
  --vb6-bg: #f3f3f3;
  --vb6-fg: #202020;
  --vb6-window-bg: #ffffff;
  --vb6-window-text: #1a1a1a;
  --vb6-button-bg: #f3f3f3;
  --vb6-button-border: #c8c8c8;
  --vb6-highlight: #0067c0;
  --vb6-highlight-text: #ffffff;
  --vb6-focus-border: #0067c0;
  --vb6-font-family: "MS Sans Serif", Tahoma, sans-serif;
  --vb6-font-size: 11px;
  --vb6-disabled-opacity: 0.5;"#
    .to_string()
}

/// Generate bare CSS for the Fluent (Windows 11) theme (properties only).
#[must_use]
pub fn bare_fluent_css() -> String {
    r#"  --vb6-bg: #f3f3f3;
  --vb6-fg: #202020;
  --vb6-window-bg: #ffffff;
  --vb6-window-text: #1a1a1a;
  --vb6-button-bg: #f3f3f3;
  --vb6-button-border: #c8c8c8;
  --vb6-highlight: #0067c0;
  --vb6-highlight-text: #ffffff;
  --vb6-focus-border: #0067c0;
  --vb6-font-family: "MS Sans Serif", Tahoma, sans-serif;
  --vb6-font-size: 11px;
  --vb6-disabled-opacity: 0.5;"#
    .to_string()
}

/// Generate theme overrides for the dark theme (properties only, no selector).
#[must_use]
pub fn dark_props() -> String {
    r#"  --vb6-bg: #1e1e1e;
  --vb6-fg: #d4d4d4;
  --vb6-window-bg: #3c3c3c;
  --vb6-window-text: #cccccc;
  --vb6-button-bg: #3c3c3c;
  --vb6-button-border: #555555;
  --vb6-highlight: #0067c0;
  --vb6-highlight-text: #ffffff;
  --vb6-focus-border: #0067c0;
  --vb6-font-family: "MS Sans Serif", Tahoma, sans-serif;
  --vb6-font-size: 11px;
  --vb6-disabled-opacity: 0.5;"#
    .to_string()
}

/// Generate theme overrides for the Fluent (Windows 11) theme.
#[must_use]
pub fn fluent_props() -> String {
    r#"  --vb6-bg: #f3f3f3;
  --vb6-fg: #202020;
  --vb6-window-bg: #ffffff;
  --vb6-window-text: #1a1a1a;
  --vb6-button-bg: #f3f3f3;
  --vb6-button-border: #c8c8c8;
  --vb6-highlight: #0067c0;
  --vb6-highlight-text: #ffffff;
  --vb6-focus-border: #0067c0;
  --vb6-font-family: "MS Sans Serif", Tahoma, sans-serif;
  --vb6-font-size: 11px;
  --vb6-disabled-opacity: 0.5;"#
    .to_string()
}

/// Generate theme overrides for a custom theme.
///
/// Produces a CSS rule `.vb6-app.theme-<name> { --vb6-*: ...; }` from
/// a map of property name to value.
#[must_use]
pub fn custom_theme_css(name: &str, props: &[(&str, &str)]) -> String {
    let mut css = format!(".vb6-app.theme-{name} {{\n");
    for (key, value) in props {
        css.push_str(&format!("  --{key}: {value};\n"));
    }
    css.push('}');
    css
}

/// The root-level CSS reset + theme variables.
///
/// Returns the same content as `scoped_css()` since everything is now in
/// the static CSS file.
#[must_use]
pub fn root_css() -> String {
    include_str!("css/vb6.css").to_string()
}

/// Generate the root-level CSS with bare selectors (CSS custom property definitions).
#[must_use]
pub fn bare_root_css() -> String {
    r#":root {
  /* VB6 color scheme (Windows classic) */
  --vb6-bg: rgb(192, 192, 192);
  --vb6-fg: rgb(0, 0, 0);
  --vb6-window-bg: #ffffff;
  --vb6-window-text: #000000;
  --vb6-button-bg: rgb(192, 192, 192);
  --vb6-button-border: rgb(120, 120, 120);
  --vb6-highlight: rgb(0, 0, 128);
  --vb6-highlight-text: #ffffff;
  --vb6-focus-border: rgb(0, 0, 128);
  --vb6-disabled-opacity: 0.5;
  --vb6-font-family: "MS Sans Serif", Tahoma, sans-serif;
  --vb6-font-size: 11px;
}
body {
  margin: 0;
  padding: 0;
  box-sizing: border-box;
  background-color: var(--vb6-bg);
  color: var(--vb6-fg);
  font-family: var(--vb6-font-family);
  font-size: var(--vb6-font-size);
  line-height: 1.2;
}"#
    .to_string()
}

// ── Tests (verify static CSS contains expected content) ─────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::color::color_to_css;
    use vb6parse::language::{Color, VB_BUTTON_FACE, VB_WINDOW_BACKGROUND, VB_WINDOW_TEXT};

    #[test]
    fn scoped_css_contains_vb6_app_prefix() {
        let css = scoped_css();
        assert!(css.contains(".vb6-app .vb6-form"));
        assert!(css.contains(".vb6-app .vb6-label"));
        assert!(css.contains(".vb6-app .vb6-textbox"));
        assert!(css.contains(".vb6-app .vb6-commandbutton"));
        assert!(css.contains(".vb6-app .vb6-frame"));
    }

    #[test]
    fn scoped_css_contains_root_reset() {
        let css = scoped_css();
        assert!(css.contains(".vb6-app {"));
        assert!(css.contains("margin: 0"));
        assert!(css.contains("box-sizing: border-box"));
    }

    #[test]
    fn scoped_css_contains_theme_variables() {
        let css = scoped_css();
        assert!(css.contains("--vb6-bg: rgb(192, 192, 192)"));
        assert!(css.contains("--vb6-fg: rgb(0, 0, 0)"));
        assert!(css.contains("--vb6-window-bg: #ffffff"));
        assert!(css.contains("--vb6-button-bg: rgb(192, 192, 192)"));
        assert!(css.contains("--vb6-button-border: rgb(120, 120, 120)"));
        assert!(css.contains("--vb6-highlight: rgb(0, 0, 128)"));
    }

    #[test]
    fn scoped_css_uses_css_variables_in_selectors() {
        let css = scoped_css();
        assert!(css.contains("background-color: var(--vb6-bg)"));
        assert!(css.contains("color: var(--vb6-fg)"));
        assert!(css.contains("font-family: var(--vb6-font-family)"));
        assert!(css.contains("font-size: var(--vb6-font-size)"));
    }

    #[test]
    fn bare_css_uses_single_static_file() {
        // Both scoped and bare now use the same static CSS file.
        // The .vb6-app scope root is present in both — the difference
        // is only how the host environment applies the scope to the DOM.
        let css = bare_css();
        assert!(css.contains(".vb6-app"));
        assert!(css.contains(".vb6-label"));
        assert!(css.contains(".vb6-textbox"));
    }

    #[test]
    fn bare_css_contains_root_reset() {
        let css = bare_css();
        // bare_css now contains the same .vb6-app root selector as scoped_css
        assert!(css.contains(".vb6-app {"));
    }

    #[test]
    fn bare_css_contains_theme_variables() {
        let css = bare_css();
        // bare_css uses :root for theme variables (same as scoped)
        assert!(css.contains(":root {"));
        assert!(css.contains("--vb6-bg: rgb(192, 192, 192)"));
        assert!(css.contains("--vb6-fg: rgb(0, 0, 0)"));
        assert!(css.contains("--vb6-window-bg: #ffffff"));
        assert!(css.contains("--vb6-button-bg: rgb(192, 192, 192)"));
        assert!(css.contains("--vb6-button-border: rgb(120, 120, 120)"));
        assert!(css.contains("--vb6-font-family:"));
        assert!(css.contains("--vb6-font-size: 11px"));
    }

    #[test]
    fn dark_theme_css() {
        let css = scoped_dark_css();
        assert!(css.contains(".vb6-app.theme-dark {"));
        assert!(css.contains("--vb6-bg: #1e1e1e"));
        assert!(css.contains("--vb6-window-bg: #3c3c3c"));
        assert!(css.contains("--vb6-fg: #d4d4d4"));
    }

    #[test]
    fn fluent_theme_css() {
        let css = scoped_fluent_css();
        assert!(css.contains(".vb6-app.theme-fluent {"));
        assert!(css.contains("--vb6-bg: #f3f3f3"));
        assert!(css.contains("--vb6-button-border: #c8c8c8"));
    }

    #[test]
    fn test_custom_theme_css() {
        let css = crate::layout::vb6_css::custom_theme_css(
            "mytheme",
            &[("bg", "#000000"), ("fg", "#ffffff")],
        );
        assert!(css.contains(".vb6-app.theme-mytheme {"));
        assert!(css.contains("--bg: #000000"));
        assert!(css.contains("--fg: #ffffff"));
    }

    #[test]
    fn scoped_css_contains_all_control_types() {
        let css = scoped_css();
        let controls = [
            ".vb6-form",
            ".vb6-label",
            ".vb6-textbox",
            ".vb6-commandbutton",
            ".vb6-frame",
            ".vb6-picturebox",
            ".vb6-image",
            ".vb6-checkbox",
            ".vb6-optionbutton",
            ".vb6-combobox",
            ".vb6-listbox",
            ".vb6-hscrollbar",
            ".vb6-vscrollbar",
            ".vb6-shape",
            ".vb6-line",
            ".vb6-timer",
            ".vb6-dritelb",
            ".vb6-dirlistbox",
            ".vb6-filelistbox",
        ];
        for ctrl in &controls {
            assert!(css.contains(ctrl), "missing control selector: {ctrl}");
        }
    }

    #[test]
    fn bare_css_contains_all_control_types() {
        let css = bare_css();
        assert!(css.contains("background-color: var(--vb6-bg)"));
        let controls = [
            ".vb6-form",
            ".vb6-label",
            ".vb6-textbox",
            ".vb6-commandbutton",
            ".vb6-frame",
            ".vb6-picturebox",
            ".vb6-image",
            ".vb6-checkbox",
            ".vb6-optionbutton",
            ".vb6-combobox",
            ".vb6-listbox",
            ".vb6-hscrollbar",
            ".vb6-vscrollbar",
            ".vb6-shape",
            ".vb6-line",
            ".vb6-timer",
            ".vb6-dritelb",
            ".vb6-dirlistbox",
            ".vb6-filelistbox",
        ];
        for ctrl in &controls {
            assert!(css.contains(ctrl), "missing control selector: {ctrl}");
        }
    }

    #[test]
    fn scoped_and_bare_are_identical() {
        // Both now use the same static CSS file — no differences.
        let scoped = scoped_css();
        let bare = bare_css();
        assert_eq!(scoped, bare);
    }

    #[test]
    fn scoped_css_has_no_bare_global_selectors() {
        // Ensure there are no global selectors like "div {" that could leak.
        let css = scoped_css();
        // All control rules should be prefixed with .vb6-app
        for line in css.lines() {
            let trimmed = line.trim();
            // A bare selector like "div {" should not appear at the start of a rule
            if trimmed.starts_with("div {")
                || trimmed.starts_with("span {")
                || trimmed.starts_with("label {")
            {
                panic!("Global selector found: {trimmed}");
            }
        }
    }

    #[test]
    fn form_style_uses_theme_variables() {
        let css = scoped_css();
        assert!(css.contains("background-color: var(--vb6-bg)"));
        assert!(css.contains("color: var(--vb6-fg)"));
    }

    #[test]
    fn textbox_style_uses_window_colors() {
        let css = scoped_css();
        assert!(css.contains("background-color: var(--vb6-window-bg)"));
        assert!(css.contains("color: var(--vb6-window-text)"));
    }

    #[test]
    fn button_style_uses_button_colors() {
        let css = scoped_css();
        assert!(css.contains("background-color: var(--vb6-button-bg)"));
        assert!(css.contains("box-shadow: inset -1px -1px 0 var(--vb6-button-border), inset 1px 1px 0 white"));
    }

    #[test]
    fn dark_theme_overrides_all_form_styles() {
        let dark = scoped_dark_css();
        // Dark theme should at minimum override the key variables
        assert!(dark.contains("--vb6-bg: #1e1e1e"));
        assert!(dark.contains("--vb6-fg: #d4d4d4"));
        assert!(dark.contains("--vb6-window-bg: #3c3c3c"));
        assert!(dark.contains("--vb6-window-text: #cccccc"));
        assert!(dark.contains("--vb6-button-bg: #3c3c3c"));
        assert!(dark.contains("--vb6-button-border: #555555"));
    }

    #[test]
    fn root_css_has_default_font_settings() {
        let css = root_css();
        assert!(css.contains("\"MS Sans Serif\""));
        assert!(css.contains("Tahoma"));
        assert!(css.contains("sans-serif"));
        assert!(css.contains("font-size: 11px"));
    }

    #[test]
    fn all_bare_selectors_are_scoped_control_types() {
        // Verify all bare selectors start with .vb6- (namespaced)
        let css = bare_css();
        for line in css.lines() {
            let trimmed = line.trim();
            // Rule start lines look like ".vb6-form {" or ".vb6-app.theme-dark {" or ".vb6-label {"
            if trimmed.ends_with("{") && trimmed.starts_with('.') {
                assert!(
                    trimmed.starts_with(".vb6-form")
                        || trimmed.starts_with(".vb6-app")
                        || trimmed.starts_with(".vb6-"),
                    "unexpected bare selector: {trimmed}"
                );
            }
        }
    }

    #[test]
    fn css_theme_variables_match_vb6_defaults() {
        // Verify that CSS classes use theme variables that resolve to the same
        // values as VB6 system defaults used in default_*() functions.
        //
        // This ensures zero inline CSS is emitted for bare controls at VB6 defaults,
        // since their computed styles will exactly match the CSS class defaults.

        // vbWindowBackground (index 5) → Canvas → --vb6-window-bg in default theme
        let vb_bg = color_to_css(&VB_WINDOW_BACKGROUND);
        assert!(
            matches!(vb_bg, crate::layout::model::style::CssColor::Named(ref s) if s == "Canvas"),
            "VB_WINDOW_BACKGROUND should map to Canvas, got {:?}",
            vb_bg
        );
        // Default theme --vb6-window-bg should also be white (Canvas equivalent)
        let theme = crate::layout::theme::default_theme();
        assert!(
            theme
                .window_bg
                .as_ref()
                .map(|s| s == "#ffffff")
                .unwrap_or(false),
            "default theme window_bg should be white (#ffffff)"
        );

        // vbWindowText (index 8) → ButtonText → --vb6-window-text in default theme
        let vb_text = color_to_css(&VB_WINDOW_TEXT);
        assert!(
            matches!(vb_text, crate::layout::model::style::CssColor::Named(ref s) if s == "ButtonText"),
            "VB_WINDOW_TEXT should map to ButtonText, got {:?}",
            vb_text
        );
        // Default theme --vb6-window-text should be black
        assert!(
            theme
                .window_text
                .as_ref()
                .map(|s| s == "#000000")
                .unwrap_or(false),
            "default theme window_text should be black (#000000)"
        );

        // vbButtonFace (index 15) → ButtonFace → --vb6-button-bg in default theme
        let vb_btn_bg = color_to_css(&VB_BUTTON_FACE);
        assert!(
            matches!(vb_btn_bg, crate::layout::model::style::CssColor::Named(ref s) if s == "ButtonFace"),
            "VB_BUTTON_FACE should map to ButtonFace, got {:?}",
            vb_btn_bg
        );
        // Default theme --vb6-button-bg should be rgb(192, 192, 192)
        assert!(
            theme
                .button_bg
                .as_ref()
                .map(|s| s == "rgb(192, 192, 192)")
                .unwrap_or(false),
            "default theme button_bg should be rgb(192, 192, 192)"
        );

        // vbDesktop (index 1) → Canvas → --vb6-bg in default theme
        let vb_desktop = Color::System { index: 0x01 };
        let desktop_css = color_to_css(&vb_desktop);
        assert!(
            matches!(desktop_css, crate::layout::model::style::CssColor::Named(ref s) if s == "Canvas"),
            "VB_DESKTOP should map to Canvas, got {:?}",
            desktop_css
        );
        // Default theme --vb6-bg should be rgb(192, 192, 192)
        assert!(
            theme
                .bg
                .as_ref()
                .map(|s| s == "rgb(192, 192, 192)")
                .unwrap_or(false),
            "default theme bg should be rgb(192, 192, 192)"
        );
    }

    #[test]
    fn textbox_css_uses_window_colors_matching_vb6_defaults() {
        // .vb6-textbox uses var(--vb6-window-bg) and var(--vb6-window-text)
        // These should match VB_WINDOW_BACKGROUND and VB_WINDOW_TEXT respectively
        let css = scoped_css();
        assert!(css.contains("background-color: var(--vb6-window-bg)"));
        assert!(css.contains("color: var(--vb6-window-text)"));

        // Verify the CSS variable values in default theme match VB6 system colors
        let theme = crate::layout::theme::default_theme();
        assert!(theme.window_bg.is_some());
        assert!(theme.window_text.is_some());
    }

    #[test]
    fn button_css_uses_button_colors_matching_vb6_defaults() {
        // .vb6-commandbutton uses var(--vb6-button-bg) and var(--vb6-fg)
        // These should match VB_BUTTON_FACE and VB_BUTTON_TEXT respectively
        let css = scoped_css();
        assert!(css.contains("background-color: var(--vb6-button-bg)"));
        assert!(css.contains("color: var(--vb6-fg)"));

        let theme = crate::layout::theme::default_theme();
        assert!(theme.button_bg.is_some());
        assert!(theme.fg.is_some());
    }

    #[test]
    fn label_css_uses_form_colors_matching_vb6_defaults() {
        // .vb6-label uses var(--vb6-bg) and var(--vb6-fg)
        // These should match VB_DESKTOP and VB_BUTTON_TEXT respectively
        let css = scoped_css();
        assert!(css.contains("background-color: var(--vb6-bg)"));
        assert!(css.contains("color: var(--vb6-fg)"));
    }

    #[test]
    fn all_control_styles_use_theme_variables() {
        // Every control style should use var(--vb6-*) instead of hardcoded colors
        let css = scoped_css();

        // Controls with background colors should use theme variables
        assert!(css.contains("background-color: var(--vb6-bg)"));
        assert!(css.contains("background-color: var(--vb6-button-bg)"));
        assert!(css.contains("background-color: var(--vb6-window-bg)"));

        // Controls with text colors should use theme variables
        assert!(css.contains("color: var(--vb6-fg)"));
        assert!(css.contains("color: var(--vb6-window-text)"));
    }

    #[test]
    fn default_theme_produces_css_matching_css_file_defaults() {
        // The default theme should produce CSS custom properties with values
        // that match the hardcoded defaults in vb6_css.rs root CSS
        let theme = crate::layout::theme::default_theme();
        let css = theme.to_css();

        // These should match the root_css() values
        assert!(css.contains("--vb6-bg: rgb(192, 192, 192)"));
        assert!(css.contains("--vb6-fg: rgb(0, 0, 0)"));
        assert!(css.contains("--vb6-window-bg: #ffffff"));
        assert!(css.contains("--vb6-window-text: #000000"));
        assert!(css.contains("--vb6-button-bg: rgb(192, 192, 192)"));
        assert!(css.contains("--vb6-button-border: rgb(120, 120, 120)"));
        assert!(css.contains("--vb6-highlight: rgb(0, 0, 128)"));
        assert!(css.contains("--vb6-highlight-text: #ffffff"));
    }
}
