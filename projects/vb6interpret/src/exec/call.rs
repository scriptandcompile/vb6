//! The `Call` statement family: explicit `Call`, bare sub invocations,
//! `MsgBox`/`Beep`/`Shell` statement forms, and `Debug.Print` routing.

use vb6core::error::{VBError, err_number};
use vb6parse::parsers::SyntaxKind;
use vb6parse::parsers::cst::CstNode;

use super::super::program;
use crate::error::{BuiltinCallInfo, RunResult};
use crate::interpreter::{Flow, Interpreter};

impl Interpreter {
    /// `Call` statement: `Debug.Print`, sub-procedure calls, and `MsgBox`.
    pub(crate) fn exec_call(&mut self, node: &CstNode) -> RunResult<Flow> {
        // Debug.Print ...
        let is_debug = node
            .first_child_by_kind(SyntaxKind::Identifier)
            .is_some_and(|i| i.text().trim().eq_ignore_ascii_case("debug"))
            && node.contains_kind(SyntaxKind::PrintKeyword);
        if is_debug {
            self.print_node(node)?;
            return Ok(Flow::Next);
        }

        let name = node
            .children()
            .iter()
            .find(|c| program::is_identifier_like(c) && c.kind() != SyntaxKind::CallKeyword)
            .map(|t| t.text().trim().to_string())
            .unwrap_or_default();

        let argument_list = node.first_child_by_kind(SyntaxKind::ArgumentList);
        let (args, spread_values) = match argument_list {
            Some(list) => self.eval_args_with_spread(list)?,
            None => (Vec::new(), Vec::new()),
        };

        // User-defined Sub.
        if self.procedures.contains_key(&name.to_lowercase()) {
            if let Some(procedure) = self.procedures.get(&name.to_lowercase())
                && procedure
                    .params
                    .iter()
                    .zip(spread_values.iter())
                    .any(|(param, spread)| *spread && param.by_ref)
            {
                return Err(self.error_here(
                    VBError::with_description(
                        err_number::INVALID_PROCEDURE_CALL,
                        "Spread arguments cannot bind to ByRef parameters",
                    ),
                    None,
                ));
            }
            let flow = self.call_sub(&name, args)?;
            return Ok(flow);
        }

        // Compute byte ranges for parameter-specific error highlighting.
        let arg_byte_ranges = argument_list.map(|list| {
            list.children_by_kind(SyntaxKind::Argument)
                .map(|arg| arg.byte_range())
                .collect()
        });

        // Dotted control calls (`cboItems.AddItem "Item 1"`): when the
        // receiver is a form control, dispatch to the control's method.
        if let Some(dot_index) = node
            .children()
            .iter()
            .position(|c| c.kind() == SyntaxKind::PeriodOperator)
        {
            let children = node.children();
            let receiver = children[..dot_index]
                .iter()
                .find(|c| program::is_identifier_like(c));
            let method = children[dot_index + 1..]
                .iter()
                .find(|c| program::is_identifier_like(c));
            if let (Some(receiver), Some(method)) = (receiver, method)
                && self.is_form_control(receiver.text().trim())
            {
                return self
                    .call_control_method(receiver.text().trim(), method.text().trim(), &args)
                    .map(|()| Flow::Next)
                    .map_err(|e| self.error_here(e, None));
            }
        }

        match name.to_lowercase().as_str() {
            "msgbox" => {
                // Full `MsgBox` semantics: the interaction backend shows the
                // dialog (or records it) and the return value is discarded
                // because this form is a statement, not a function call.
                crate::builtins::call_builtin("msgbox", &args).map_err(|e| {
                    let param_info = e
                        .param_index
                        .map(|idx| (idx, e.param_name.clone().unwrap_or_default()));
                    let call_info = param_info.map(|(param_index, param_name)| BuiltinCallInfo {
                        param_index,
                        param_name,
                        arg_byte_ranges: arg_byte_ranges.clone(),
                    });
                    self.error_here(e, call_info)
                })?;
                Ok(Flow::Next)
            }
            // `Beep` is a registered builtin Sub; a `Call` discards its
            // (always `Empty`) return value.
            "beep" => {
                crate::builtins::call_builtin("beep", &args).map_err(|e| {
                    let param_info = e
                        .param_index
                        .map(|idx| (idx, e.param_name.clone().unwrap_or_default()));
                    let call_info = param_info.map(|(param_index, param_name)| BuiltinCallInfo {
                        param_index,
                        param_name,
                        arg_byte_ranges: arg_byte_ranges.clone(),
                    });
                    self.error_here(e, call_info)
                })?;
                Ok(Flow::Next)
            }
            // `Shell "prog"` statement form: the backend starts the program
            // (or records the request) and the task ID is discarded because
            // this form is a statement, not a function call.
            "shell" => {
                crate::builtins::call_builtin("shell", &args).map_err(|e| {
                    let param_info = e
                        .param_index
                        .map(|idx| (idx, e.param_name.clone().unwrap_or_default()));
                    let call_info = param_info.map(|(param_index, param_name)| BuiltinCallInfo {
                        param_index,
                        param_name,
                        arg_byte_ranges: arg_byte_ranges.clone(),
                    });
                    self.error_here(e, call_info)
                })?;
                Ok(Flow::Next)
            }
            _ => Err(self.error_here(VBError::new(err_number::SUB_OR_FUNCTION_NOT_DEFINED), None)), // Sub or Function not defined
        }
    }
}
