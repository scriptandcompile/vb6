//! Bare (parenthesis-less) calls to zero-argument builtin functions.
//!
//! VB6 calls its zero-argument `Date`, `Time`, `Time$`, `Now` and `Timer`
//! functions without parentheses in the common case, e.g. in
//! `Debug.Print "at " & Time$`; the bare name is the *call*, not a variable.

use vb6interpret::run_source;

/// The interpreter clock always answers in `HH:MM:SS` for `Time$`.
#[test]
fn bare_time_dollar_is_the_call() {
    let output = run_source(
        "Attribute VB_Name = \"M\"\nSub Main()\n    Debug.Print \"at \" & Time$\nEnd Sub\n",
    )
    .expect("Time$ should evaluate");
    let line = output.into_iter().next().unwrap();
    let time = line.strip_prefix("at ").expect("prefix in {line:?}");
    assert!(
        time.as_bytes()[2] == b':' && time.as_bytes()[5] == b':',
        "not HH:MM:SS: {time}"
    );
}

/// `Now` without parentheses is the builtin, not an undeclared variable.
#[test]
fn bare_now_is_the_call() {
    let output =
        run_source("Attribute VB_Name = \"M\"\nSub Main()\n    Debug.Print Now\nEnd Sub\n")
            .expect("Now should evaluate");
    assert!(
        output[0].contains(':'),
        "expected a date-time stamp, got {:?}",
        output[0]
    );
}

/// A variable of the same name wins, like any procedure name.
#[test]
fn variable_named_like_a_builtin_uses_it() {
    let output = run_source(
        "Attribute VB_Name = \"M\"\n\
         Sub Main()\n\
             Dim msg As String\n\
             msg = LCase$(\"NOW\") & \"!\"\n\
             Debug.Print msg\n\
         End Sub\n",
    )
    .expect("LCase$ should evaluate");
    assert_eq!(output, ["now!"]);
}
