//! The failure sort, per `weaver-analysis-Spec` section 10 as of 2026-12-26:
//! a scored run's failed tasks, each sorted to one class by a closed table,
//! on the operator's purpose of that date, to part a wrong library call from
//! wrong logic.
//!
//! **It reads one file the scoring side names, and nothing else.** A failure
//! text is one JSON line per task that did not pass, with the tracebacks a
//! second run of the scored reply kept. It is no trace: this reading stands
//! outside the drain of `stream.rs`, as `bar.rs` does, and writes no header.
//!
//! **Every row of the table is a constant here, in the Spec's order**, and a
//! class is never written beside a rule's name anywhere else, so the table
//! the answer counts by is the table that sorted. A row reads the status,
//! the exception's type, the first line of its message by fixed forms, the
//! raising frame and whether the answer stood on the stack. It names no
//! task, no benchmark and no library.
//!
//! **The answer carries no text of the run.** A type is a dotted name and
//! every other member is this table's own word or a count, so the answer
//! can be carried where the failure text cannot.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::Serialize;
use serde_json::{Map, Value};

use crate::header::RecordRead;

/// The date of the table, written on the `total` line so an answer names
/// the rules that gave it.
pub const TABLE: &str = "2026-12-26";

/// The six classes, in the order the answer counts them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Class {
    WrongLibraryCall,
    WrongLogic,
    Malformed,
    Environment,
    Limit,
    Unsorted,
}

impl Class {
    pub const ALL: [Class; 6] = [
        Class::WrongLibraryCall,
        Class::WrongLogic,
        Class::Malformed,
        Class::Environment,
        Class::Limit,
        Class::Unsorted,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Class::WrongLibraryCall => "wrong-library-call",
            Class::WrongLogic => "wrong-logic",
            Class::Malformed => "malformed",
            Class::Environment => "environment",
            Class::Limit => "limit",
            Class::Unsorted => "unsorted",
        }
    }
}

/// **The two combining orders**: a task whose tracebacks sort to more than
/// one class takes the first of an order that any of them holds, and the
/// answer gives both, on the Planner's ruling of 2026-12-24 that neither is
/// the headline alone.
///
/// Under `all` a wrong library call is last, so a task is one only where
/// every traceback read is one: that is the task a lookup of the library's
/// documents could turn by itself, and any other failure leaves it failing
/// when every call is mended. Under `any` it is first, so a task is one
/// where any traceback is: the task whose answer called a library wrongly,
/// whatever else it did. The others stand in one order in both. A limit comes first, since it ended the run; a settled fault of
/// the answer's logic comes before a refusal of the test's world; and a
/// failure that was read comes before one that was not.
pub const ALL_ORDER: [Class; 5] = [
    Class::Limit,
    Class::WrongLogic,
    Class::Environment,
    Class::Unsorted,
    Class::WrongLibraryCall,
];
pub const ANY_ORDER: [Class; 5] = [
    Class::WrongLibraryCall,
    Class::Limit,
    Class::WrongLogic,
    Class::Environment,
    Class::Unsorted,
];

/// One row of the table: its name, which the answer carries, and its class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Row {
    pub rule: &'static str,
    pub class: Class,
}

const fn row(rule: &'static str, class: Class) -> Row {
    Row { rule, class }
}

// The status rows.
const TIMEOUT: Row = row("timeout", Class::Limit);
const NO_REPLY: Row = row("no-reply", Class::Malformed);
const SYNTAX: Row = row("syntax", Class::Malformed);
const KILLED: Row = row("killed", Class::Unsorted);
const EXIT: Row = row("exit", Class::Unsorted);
// The traceback rows, in the order they are tried.
const LIBRARY_ASSERTION: Row = row("library-assertion", Class::Unsorted);
const ASSERTION: Row = row("assertion", Class::WrongLogic);
const MEMORY: Row = row("memory", Class::Limit);
const ANSWER_RAISED: Row = row("answer-raised", Class::WrongLogic);
const OS_ERROR: Row = row("os-error", Class::Environment);
const OUTSIDE_ANSWER: Row = row("outside-answer", Class::WrongLogic);
const TEST_DOUBLE: Row = row("test-double", Class::Environment);
const DOUBLE_RAISED: Row = row("double-raised", Class::WrongLogic);
const IMPORT_NAME: Row = row("import-name", Class::WrongLibraryCall);
const NONE_VALUE: Row = row("none-value", Class::WrongLogic);
const OWN_NAME: Row = row("own-name", Class::WrongLogic);
const ATTRIBUTE_OF_SELF: Row = row("attribute-of-self", Class::Unsorted);
const SIGNATURE: Row = row("signature", Class::WrongLibraryCall);
const ATTRIBUTE_OF_MODULE: Row = row("attribute-of-module", Class::WrongLibraryCall);
const ATTRIBUTE_OF_TYPE: Row = row("attribute-of-type", Class::WrongLibraryCall);
const ATTRIBUTE_OF_VALUE: Row = row("attribute-of-value", Class::Unsorted);
const ATTRIBUTE_OF_OBJECT: Row = row("attribute-of-object", Class::WrongLibraryCall);
const ATTRIBUTE_UNREAD: Row = row("attribute-unread", Class::Unsorted);
const VALUE_TYPE: Row = row("value-type", Class::WrongLogic);
const ARGUMENT_TYPE: Row = row("argument-type", Class::Unsorted);
const NAME_UNDEFINED: Row = row("name-undefined", Class::WrongLogic);
const VALUE_IN_LIBRARY: Row = row("value-in-library", Class::WrongLogic);
const VALUE_IN_ANSWER: Row = row("value-in-answer", Class::WrongLogic);
const UNREAD_TYPE: Row = row("unread-type", Class::Unsorted);
// The row for a chain that shows two failures and does not say which one
// failed the task.
const TWO_FAILURES: Row = row("two-failures", Class::Unsorted);
// The rows for what was not there to read.
const NO_TRACEBACK: Row = row("no-traceback", Class::Unsorted);
const TRACEBACK_CUT: Row = row("traceback-cut", Class::Unsorted);
const TRACEBACK_UNREAD: Row = row("traceback-unread", Class::Unsorted);

/// Every row, in the Spec's order: the answer writes one `rule` line for
/// each, so a row that sorts nothing is seen beside one that sorts nearly
/// everything.
pub const ROWS: [Row; 33] = [
    TIMEOUT,
    NO_REPLY,
    SYNTAX,
    KILLED,
    EXIT,
    LIBRARY_ASSERTION,
    ASSERTION,
    MEMORY,
    ANSWER_RAISED,
    OS_ERROR,
    OUTSIDE_ANSWER,
    TEST_DOUBLE,
    DOUBLE_RAISED,
    IMPORT_NAME,
    NONE_VALUE,
    OWN_NAME,
    ATTRIBUTE_OF_SELF,
    SIGNATURE,
    ATTRIBUTE_OF_MODULE,
    ATTRIBUTE_OF_TYPE,
    ATTRIBUTE_OF_VALUE,
    ATTRIBUTE_OF_OBJECT,
    ATTRIBUTE_UNREAD,
    VALUE_TYPE,
    ARGUMENT_TYPE,
    NAME_UNDEFINED,
    VALUE_IN_LIBRARY,
    VALUE_IN_ANSWER,
    UNREAD_TYPE,
    TWO_FAILURES,
    NO_TRACEBACK,
    TRACEBACK_CUT,
    TRACEBACK_UNREAD,
];

/// The statuses whose name says the file did not compile.
const SYNTAX_STATUSES: [&str; 3] = [
    "error:SyntaxError",
    "error:IndentationError",
    "error:TabError",
];

/// The operating system's exception types, Python's own.
const OS_TYPES: [&str; 18] = [
    "OSError",
    "IOError",
    "EnvironmentError",
    "FileNotFoundError",
    "FileExistsError",
    "NotADirectoryError",
    "IsADirectoryError",
    "PermissionError",
    "BlockingIOError",
    "ChildProcessError",
    "ConnectionError",
    "BrokenPipeError",
    "ConnectionAbortedError",
    "ConnectionRefusedError",
    "ConnectionResetError",
    "InterruptedError",
    "ProcessLookupError",
    "TimeoutError",
];

/// The types that say an operation refused a value, a key or an index.
/// `LookupError` alone is not among them: a library raises it for a
/// resource it could not find.
const VALUE_TYPES: [&str; 13] = [
    "ValueError",
    "KeyError",
    "IndexError",
    "ZeroDivisionError",
    "OverflowError",
    "ArithmeticError",
    "FloatingPointError",
    "UnicodeError",
    "UnicodeDecodeError",
    "UnicodeEncodeError",
    "UnicodeTranslateError",
    "StopIteration",
    "RecursionError",
];

/// The language's own value types: an attribute asked of one is a plain
/// value of another type than the answer took it for, and no text says
/// whether a library returned it or the answer computed it.
const VALUE_BUILTINS: [&str; 13] = [
    "str",
    "bytes",
    "bytearray",
    "int",
    "float",
    "complex",
    "bool",
    "list",
    "tuple",
    "dict",
    "set",
    "frozenset",
    "range",
];

/// Parts of Python's own messages for a call whose arguments did not fit
/// the callee's signature.
const SIGNATURE_FORMS: [&str; 18] = [
    "got an unexpected keyword argument",
    "got multiple values for argument",
    "got multiple values for keyword argument",
    "required positional argument",
    "required keyword-only argument",
    "positional argument but",
    "positional arguments but",
    "takes no arguments",
    "takes no keyword arguments",
    "takes exactly",
    "takes at most",
    "takes at least",
    "is an invalid keyword argument for",
    "needs an argument",
    "missing a required argument",
    "too many positional arguments",
    " argument, got ",
    " arguments, got ",
];

/// Parts of Python's own messages for an operator or protocol of the
/// language that met a value of the wrong type.
const OPERATOR_FORMS: [&str; 16] = [
    "unsupported operand type(s) for ",
    " object is not subscriptable",
    " object is not iterable",
    " object is not callable",
    " object is not an iterator",
    "cannot unpack non-iterable ",
    " has no len()",
    " not supported between instances of ",
    " indices must be integers",
    " object cannot be interpreted as an integer",
    "can only concatenate ",
    "unhashable type: ",
    " object does not support item assignment",
    " object does not support item deletion",
    "can't multiply sequence by non-int",
    "bad operand type for ",
];

/// The functions of `solution.py` that are the test's by name, beside any
/// that begins `test`.
const TEST_FUNCTIONS: [&str; 5] = ["setUp", "tearDown", "setUpClass", "tearDownClass", "check"];

/// What stands before a type's name where Python writes it between quotes
/// in a message: a test's double is told by a type whose name holds `Mock`
/// in such a place, and by nothing else that holds the word.
const QUOTED_AFTER: [&str; 5] = ["not ", "instances of ", " and ", "type ", "got "];

/// Where Python writes a type's name bare in a message: what stands before
/// it and what after.
const BARE_FORMS: [(&str, &str); 3] = [
    ("non-iterable ", " object"),
    ("instance, ", " found"),
    ("<", " "),
];

/// The names Python keeps for `OSError` beside its own. A `raise` of one
/// is a `raise` of `OSError`, and the traceback prints it so.
const OS_ERROR_ALIASES: [&str; 2] = ["IOError", "EnvironmentError"];

/// The path part of the standard library's test package, whose frames are
/// the test's wherever they stand: a double the answer calls is the test's.
const TEST_PACKAGE: &str = "/unittest/";

/// The path parts of the testing packages libraries ship beside their own
/// code. Their frames are the test's where a test calls them, and a
/// library's where the answer's own frame does.
const TESTING_PARTS: [&str; 2] = ["/testing/", "/_testing/"];

const HEAD: &str = "Traceback (most recent call last):";
/// The line that opens and closes a quoted part of a message, as the
/// standard library writes a worker's traceback into one.
const QUOTE: &str = "\"\"\"";
const CHAINS: [&str; 2] = [
    "During handling of the above exception, another exception occurred:",
    "The above exception was the direct cause of the following exception:",
];
/// The one file that holds the answer and then the tests.
const SOLUTION: &str = "solution.py";

/// A frame's kind, by its path and its function.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Answer,
    Test,
    Library,
    Runner,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Answer => "answer",
            Kind::Test => "test",
            Kind::Library => "library",
            Kind::Runner => "runner",
        }
    }
}

struct Frame {
    path: String,
    line: u64,
    function: Option<String>,
    /// The frame's source line, less its four spaces.
    source: Option<String>,
}

struct Block {
    frames: Vec<Frame>,
    kind: String,
    message: String,
}

/// An exception's type as Python prints it: a dotted name, each part an
/// identifier of the language, in any script, or `<locals>` after the
/// first, which is how a class defined inside a function is named.
fn type_name(text: &str) -> bool {
    !text.is_empty()
        && text.split('.').enumerate().all(|(index, part)| {
            if index > 0 && part == "<locals>" {
                return true;
            }
            let mut chars = part.chars();
            chars
                .next()
                .is_some_and(|first| first.is_alphabetic() || first == '_')
                && chars.all(|c| c.is_alphanumeric() || c == '_')
        })
}

/// An exception line: `<type>` alone, or `<type>: <message>`, cut at its
/// first `: `.
fn exception_line(line: &str) -> Option<(&str, &str)> {
    let (kind, message) = line.split_once(": ").unwrap_or((line, ""));
    type_name(kind).then_some((kind, message))
}

/// `  File "<path>", line <n>[, in <function>]`. The path ends at the last
/// `", line ` of the line, so a path that holds a quote is read whole.
fn frame(line: &str) -> Option<Frame> {
    let rest = line.strip_prefix("  File \"")?;
    let at = rest.rfind("\", line ")?;
    let tail = &rest[at + "\", line ".len()..];
    let (number, function) = match tail.find(", in ") {
        Some(cut) => (&tail[..cut], Some(tail[cut + ", in ".len()..].to_string())),
        None => (tail, None),
    };
    if number.is_empty() || !number.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    Some(Frame {
        path: rest[..at].to_string(),
        line: number.parse().ok()?,
        function,
        source: None,
    })
}

/// A traceback's blocks, or nothing where the text is not in the grammar:
/// **a text that is not in it is not guessed at.**
///
/// A block opens with the header and its frames. The text's first may open
/// with neither: Python prints a cause that was never raised as its
/// exception line alone. A block ends where an empty line, a chain line, an
/// empty line and the header follow, so a later block with no header is
/// lines of the message before it. The last block is the exception that
/// ended the test and always has its header.
///
/// **A message can hold a traceback of its own**, where the answer raised
/// with one formatted into its text, and that text can hold a chain line
/// between empty lines as a real chain does. Nothing in the text parts the
/// two, so where a message has held the header and a chain's join follows,
/// the text is not in the grammar. A part of a message between two lines of
/// three double quotes is passed over whole, the standard library's own
/// form for a worker's traceback, and a text that ends inside such a part
/// is not in the grammar: one such line alone is a message's own, and what
/// was passed over after it may have been blocks.
fn parse(text: &str) -> Option<Vec<Block>> {
    let lines: Vec<&str> = text.split('\n').collect();
    let mut blocks = Vec::new();
    let mut at = 0;
    loop {
        let headed = lines.get(at) == Some(&HEAD);
        let mut frames = Vec::new();
        if headed {
            at += 1;
            while let Some(line) = lines.get(at) {
                if let Some(mut read) = frame(line) {
                    at += 1;
                    while let Some(own) = lines.get(at).and_then(|l| l.strip_prefix("    ")) {
                        if read.source.is_none() {
                            read.source = Some(own.to_string());
                        }
                        at += 1;
                    }
                    frames.push(read);
                } else if line.starts_with("  [Previous line repeated ") {
                    at += 1;
                } else {
                    break;
                }
            }
        }
        let (kind, message) = exception_line(lines.get(at)?)?;
        at += 1;
        blocks.push(Block {
            frames,
            kind: kind.to_string(),
            message: message.to_string(),
        });
        // The rest of the message, to the text's end or the next block.
        let mut embedded = message.contains(HEAD);
        let mut quoted = false;
        loop {
            let Some(line) = lines.get(at) else {
                return (headed && !quoted).then_some(blocks);
            };
            if *line == QUOTE {
                quoted = !quoted;
            } else if !quoted {
                let joins = line.is_empty()
                    && lines.get(at + 1).is_some_and(|l| CHAINS.contains(l))
                    && lines.get(at + 2) == Some(&"")
                    && lines.get(at + 3) == Some(&HEAD);
                if joins {
                    if embedded {
                        return None;
                    }
                    at += 3;
                    break;
                }
                if line.contains(HEAD) {
                    embedded = true;
                }
            }
            at += 1;
        }
    }
}

/// A function of `solution.py` that is the test's by name.
fn test_function(function: &str) -> bool {
    function.starts_with("test") || TEST_FUNCTIONS.contains(&function)
}

/// **Which frames are the test's by name.** A function named as a test is
/// the test's where it is entered from outside the file or from frames the
/// name rule already gave the test: once a frame of `solution.py` under any
/// other plain name stands before it in its block, the name says nothing,
/// since an answer may name its own helper `check` or `test_port`. `other`
/// says such a frame stood before the block's first.
fn named_tests(frames: &[Frame], mut other: bool) -> Vec<bool> {
    frames
        .iter()
        .map(|frame| {
            let Some(function) = frame.function.as_deref() else {
                return false;
            };
            if frame.path != SOLUTION || function.starts_with('<') {
                return false;
            }
            if test_function(function) && !other {
                return true;
            }
            other = true;
            false
        })
        .collect()
}

/// **The name rule over a chain.** The last block is the whole stack and is
/// read by itself. An earlier block opens in the frame that caught its
/// exception, with nothing above it, so a helper of the answer's named
/// `check` that catches its own exception would open one as a test by
/// name. The function a block opens in is still running in the block after
/// it: where that block does not give the function to the test by name,
/// the earlier block does not either.
fn named_blocks(blocks: &[Block]) -> Vec<Vec<bool>> {
    let mut named: Vec<Vec<bool>> = Vec::with_capacity(blocks.len());
    for (index, block) in blocks.iter().enumerate().rev() {
        let opens = block
            .frames
            .first()
            .filter(|frame| frame.path == SOLUTION)
            .and_then(|frame| frame.function.as_deref())
            .filter(|function| !function.starts_with('<'));
        let later = opens.zip(named.last()).and_then(|(function, after)| {
            blocks[index + 1]
                .frames
                .iter()
                .zip(after)
                .rev()
                .find(|(frame, _)| {
                    frame.path == SOLUTION && frame.function.as_deref() == Some(function)
                })
                .map(|(_, by_name)| *by_name)
        });
        named.push(named_tests(&block.frames, later == Some(false)));
    }
    named.reverse();
    named
}

/// A path of a testing package a library ships.
fn of_testing_package(path: &str) -> bool {
    TESTING_PARTS.iter().any(|part| path.contains(part))
}

/// **Each frame's kind.** `solution.py` holds the answer and then the
/// tests, and the record does not say where the tests begin, so a frame
/// there is read by its function's name and then by its line: a function
/// below the record's least test line is the test's own helper. A test's
/// helper above every failing test is read as the answer's, which the Spec
/// states as the limit of this reading.
fn kinds(frames: &[Frame], by_name: &[bool], least_test_line: Option<u64>) -> Vec<Kind> {
    let mut named = None;
    let mut read: Vec<Kind> = Vec::with_capacity(frames.len());
    for (index, (frame, by_name)) in frames.iter().zip(by_name).enumerate() {
        let kind = if frame.path == SOLUTION {
            let kind = match frame.function.as_deref() {
                None | Some("<module>") => Some(Kind::Answer),
                Some(_) if *by_name => Some(Kind::Test),
                Some(function) if function.starts_with('<') => None,
                Some(_) if least_test_line.is_some_and(|least| frame.line > least) => {
                    Some(Kind::Test)
                }
                Some(_) => Some(Kind::Answer),
            };
            if kind.is_some() {
                named = kind;
            }
            kind.or(named).unwrap_or(Kind::Answer)
        } else if frame.path.starts_with("WORK/") || frame.path == "<call>" {
            Kind::Runner
        } else if frame.path.contains(TEST_PACKAGE) {
            Kind::Test
        } else if of_testing_package(&frame.path) {
            // The answer's own call into a testing package is a call into
            // a library, and so is what that call goes on to call there.
            let above = index
                .checked_sub(1)
                .map(|above| (read[above], &frames[above]));
            match above {
                Some((Kind::Answer, _)) => Kind::Library,
                Some((Kind::Library, frame)) if of_testing_package(&frame.path) => Kind::Library,
                _ => Kind::Test,
            }
        } else {
            Kind::Library
        };
        read.push(kind);
    }
    read
}

/// Every block's kinds, the name rule carried back over the chain.
fn chain_kinds(blocks: &[Block], least_test_line: Option<u64>) -> Vec<Vec<Kind>> {
    blocks
        .iter()
        .zip(named_blocks(blocks))
        .map(|(block, by_name)| kinds(&block.frames, &by_name, least_test_line))
        .collect()
}

fn name_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// **A source line as code**: each string emptied, its comment cut, and no
/// space left before a `(` or on either side of a `.`, since Python reads
/// `a . b (c)` as `a.b(c)`. A word inside a string or a comment is not read
/// as code. **An f-string's fields are code**, and each is kept in its
/// place in brackets: `f"{self.total}"` asks `self` for `total`. A string
/// that does not close on the line is cut with the rest of it.
fn code_of(source: &str) -> String {
    let chars: Vec<char> = source.chars().collect();
    let mut code = String::new();
    let mut at = 0;
    while let Some(&c) = chars.get(at) {
        match c {
            '#' => break,
            '\'' | '"' => string_into(&chars, &mut at, &mut code),
            _ => {
                code_push(&mut code, c);
                at += 1;
            }
        }
    }
    code
}

/// One character of code, its spacing made one way.
fn code_push(code: &mut String, c: char) {
    match c {
        ' ' | '\t' | '\x0c' => {
            if !code.ends_with([' ', '.']) {
                code.push(' ');
            }
        }
        '.' | '(' => {
            if code.ends_with(' ') {
                code.pop();
            }
            code.push(c);
        }
        _ => code.push(c),
    }
}

/// The string that opens at `at`, emptied into `code`, and `at` moved past
/// it. **Three quotes close only on three**, so a quote inside such a string
/// is its text.
fn string_into(chars: &[char], at: &mut usize, code: &mut String) {
    let quote = chars[*at];
    let prefix = code.len() - code.trim_end_matches(name_char).len();
    let prefix = &code[code.len() - prefix..];
    let formatted = ["f", "rf", "fr"].contains(&prefix.to_ascii_lowercase().as_str());
    let three = |at: usize| chars[at..].starts_with(&[quote; 3]);
    let long = three(*at);
    let closes = |at: usize| if long { three(at) } else { chars[at] == quote };
    let width = if long { 3 } else { 1 };
    code.push(quote);
    code.push(quote);
    *at += width;
    while *at < chars.len() {
        if closes(*at) {
            *at += width;
            return;
        }
        match chars[*at] {
            '\\' => *at += 2,
            '{' if formatted && chars.get(*at + 1) == Some(&'{') => *at += 2,
            '{' if formatted => {
                let mut depth = 0;
                while *at < chars.len() && !closes(*at) {
                    match chars[*at] {
                        '\'' | '"' => {
                            string_into(chars, at, code);
                            continue;
                        }
                        '{' => {
                            depth += 1;
                            code_push(code, '(');
                        }
                        '}' => {
                            depth -= 1;
                            code.push(')');
                        }
                        c => code_push(code, c),
                    }
                    *at += 1;
                    if depth == 0 {
                        break;
                    }
                }
            }
            _ => *at += 1,
        }
    }
}

/// A dotted name's last part.
fn last_part(name: &str) -> &str {
    name.rsplit('.').next().unwrap_or(name)
}

/// **The line raises this exception by its own `raise`.** The word `raise`
/// outside a string and a comment is the statement, wherever it stands on
/// the line. It raises this exception where the name after it ends in the
/// exception's type, or in a name Python keeps for that type, where
/// nothing follows it, which raises again what is being handled, or where
/// a plain name follows with no call, a variable that holds an exception. A name that is called and is not the type, or
/// a dotted name that is not, did not raise this exception: the failure
/// came while the line was building what it meant to raise, and the rows
/// read it as any other line's.
fn raises(source: &str, kind: &str) -> bool {
    let code = code_of(source);
    code.match_indices("raise").any(|(at, word)| {
        let rest = &code[at + word.len()..];
        if code[..at].chars().next_back().is_some_and(name_char)
            || rest.chars().next().is_some_and(name_char)
        {
            return false;
        }
        let rest = rest.trim_start_matches(' ');
        if rest.is_empty() || rest.starts_with(';') {
            return true;
        }
        let rest = rest.trim_start_matches(['(', ' ']);
        let end = rest
            .find(|c| !name_char(c) && c != '.')
            .unwrap_or(rest.len());
        let (name, after) = rest.split_at(end);
        if name.is_empty() {
            return false;
        }
        let named = last_part(name);
        named == last_part(kind)
            || (kind == "OSError" && OS_ERROR_ALIASES.contains(&named))
            || (!name.contains('.') && !after.starts_with('('))
    })
}

/// **A message that names a test's double**: a type whose name holds `Mock`
/// in one of the places Python names a type, the name being the whole run
/// of letters around the word. The word alone, in a key or a library's own
/// name, says nothing.
fn names_double(message: &str) -> bool {
    message.match_indices("Mock").any(|(at, word)| {
        let start = message[..at]
            .char_indices()
            .rev()
            .take_while(|(_, c)| name_char(*c))
            .last()
            .map_or(at, |(index, _)| index);
        let tail = &message[at + word.len()..];
        let end = at + word.len() + tail.find(|c| !name_char(c)).unwrap_or(tail.len());
        let (before, after) = (&message[..start], &message[end..]);
        match (before.strip_suffix('\''), after.strip_prefix('\'')) {
            (Some(before), Some(after)) => {
                after.starts_with(" object")
                    || QUOTED_AFTER.iter().any(|lead| before.ends_with(lead))
                    || (before.ends_with(": ") && message.contains("operand type"))
            }
            _ => {
                (after.is_empty() && before.ends_with("not "))
                    || (before.is_empty() && after.starts_with(" object has no attribute"))
                    || BARE_FORMS
                        .iter()
                        .any(|(left, right)| before.ends_with(left) && after.starts_with(right))
            }
        }
    })
}

/// **The line calls the name after a dot, on something that is not `self`
/// or `cls`**: `statistics.mode(...)` inside the answer's own `mode`. The
/// callee is then the other thing's, whatever the answer named its own.
fn called_of_another(source: &str, name: &str) -> bool {
    let code = code_of(source);
    let call = format!(".{name}(");
    code.match_indices(&call).any(|(at, _)| {
        let before = &code[..at];
        let start = before
            .char_indices()
            .rev()
            .take_while(|(_, c)| name_char(*c))
            .last()
            .map_or(at, |(index, _)| index);
        let receiver = &before[start..];
        !(receiver == "self" || receiver == "cls") || before[..start].ends_with('.')
    })
}

/// **A signature message whose callee is the answer's own**: the name
/// before the first `()` is a function of the answer's seen in the record,
/// or names one before a `<locals>`, which is how a function defined inside
/// it is named, and the raising frame's line does not call that name on
/// another thing.
fn own_callee(message: &str, own: &BTreeSet<String>, source: Option<&str>) -> bool {
    let Some(at) = message.find("()") else {
        return false;
    };
    let callee = message[..at].rsplit(' ').next().unwrap_or("");
    let parts: Vec<&str> = callee.split('.').collect();
    let fits = match parts.as_slice() {
        [name] => own.contains(*name),
        parts => parts
            .windows(2)
            .any(|pair| pair[1] == "<locals>" && own.contains(pair[0])),
    };
    fits && !source.is_some_and(|source| called_of_another(source, last_part(callee)))
}

/// **An attribute missing on `self`**: the message is of an object's
/// attribute, and the source line asks `self` for that name, in the
/// answer's frame. The class is the answer's, and the text does not say
/// whether the attribute was the answer's to define or one a library's
/// class it extends was taken to hold.
fn attribute_of_self(message: &str, source: &str) -> bool {
    const FORM: &str = "' object has no attribute '";
    let Some(name) = message
        .find(FORM)
        .map(|at| &message[at + FORM.len()..])
        .and_then(|rest| rest.find('\'').map(|end| &rest[..end]))
        .filter(|name| !name.is_empty())
    else {
        return false;
    };
    let code = code_of(source);
    let asked = format!("self.{name}");
    code.match_indices(&asked).any(|(at, found)| {
        let before = code[..at].chars().next_back();
        let after = code[at + found.len()..].chars().next();
        !before.is_some_and(|c| name_char(c) || c == '.') && !after.is_some_and(name_char)
    })
}

/// What one traceback gave.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Read {
    row: Row,
    /// The exception's type, the raising frame's kind and whether the
    /// answer stood on the stack, where the traceback was parsed.
    seen: Option<(String, &'static str, bool)>,
}

/// One traceback of a record, as the file gave it.
struct Traceback {
    cut: bool,
    blocks: Option<Vec<Block>>,
}

/// **One traceback sorted**, or nothing where no block of it holds a frame
/// of `solution.py`: that one is the runner's own word that a failure was
/// seen, and sorts nothing. One whose earlier block holds such a frame and
/// whose last block holds none is no traceback of a test as Python prints
/// one, a message's own text read as blocks, and is not guessed at: it is
/// counted, unread, and never passed over.
fn sort_traceback(
    traceback: &Traceback,
    least_test_line: Option<u64>,
    own: &BTreeSet<String>,
) -> Option<Read> {
    let unread = |row| Some(Read { row, seen: None });
    if traceback.cut {
        return unread(TRACEBACK_CUT);
    }
    let Some(blocks) = &traceback.blocks else {
        return unread(TRACEBACK_UNREAD);
    };
    let of_the_file = |block: &Block| block.frames.iter().any(|f| f.path == SOLUTION);
    if !blocks.iter().any(of_the_file) {
        return None;
    }
    let last = blocks.len() - 1;
    if !of_the_file(&blocks[last]) {
        return unread(TRACEBACK_UNREAD);
    }
    let kinds = chain_kinds(blocks, least_test_line);
    let (row, at) = read_chain(blocks, &kinds, own, last);
    let raising = *kinds[at]
        .last()
        .expect("the block read holds a frame: the last block one of the file's, an earlier one the answer's");
    Some(Read {
        row,
        seen: Some((
            blocks[at].kind.clone(),
            raising.name(),
            kinds[at].contains(&Kind::Answer),
        )),
    })
}

/// **The block is the answer's own word about the failure before it**: its
/// own `raise` of the exception, in its own frame, or a `SystemExit`,
/// which is the answer ending the run over what it caught.
fn answers_word(block: &Block, kinds: &[Kind]) -> bool {
    block.kind == "SystemExit"
        || (kinds.last() == Some(&Kind::Answer)
            && block
                .frames
                .last()
                .and_then(|frame| frame.source.as_deref())
                .is_some_and(|source| raises(source, &block.kind)))
}

/// **Which block is read**, for the chain that ends at block `upto`: the
/// row, and the block it was read at.
///
/// The last block is the exception that ended the test. Where the block
/// before it opens in the answer's frame, the answer caught that earlier
/// exception, and the chain to it is read in its turn. Then:
/// - the later block is the answer's own word about what it caught: the
///   earlier reading is the failure;
/// - it is not, and the earlier reading is a wrong library call, or is
///   `two-failures` already, while the later block is of another class:
///   the text shows two failures, a call the library does not hold and a
///   fault in the handler or the `finally` that followed, and does not say
///   which failed the task. That is `two-failures`, and never the later
///   one by default;
/// - otherwise the answer went on after what it caught, a fallback or a
///   guarded step, and failed anew: the later block is the failure.
fn read_chain(
    blocks: &[Block],
    kinds: &[Vec<Kind>],
    own: &BTreeSet<String>,
    upto: usize,
) -> (Row, usize) {
    let raising = *kinds[upto].last().expect(
        "a block read holds a frame: the last one of the file's, an earlier one the answer's",
    );
    let here = traceback_row(
        &blocks[upto],
        raising,
        kinds[upto].contains(&Kind::Answer),
        own,
    );
    if upto == 0 || kinds[upto - 1].first() != Some(&Kind::Answer) {
        return (here, upto);
    }
    let (before, at) = read_chain(blocks, kinds, own, upto - 1);
    if answers_word(&blocks[upto], &kinds[upto]) {
        return (before, at);
    }
    let undecided = before.class == Class::WrongLibraryCall || before.rule == TWO_FAILURES.rule;
    if undecided && here.class != Class::WrongLibraryCall {
        return (TWO_FAILURES, upto);
    }
    (here, upto)
}

/// **The traceback rows, in the Spec's order**, the first that fits giving
/// the class.
fn traceback_row(block: &Block, raising: Kind, in_answer: bool, own: &BTreeSet<String>) -> Row {
    let kind = block.kind.as_str();
    let message = block.message.as_str();
    let source = block
        .frames
        .last()
        .and_then(|frame| frame.source.as_deref());
    let holds = |forms: &[&str]| forms.iter().any(|form| message.contains(form));
    if kind == "AssertionError" {
        // A testing package's helper raises it on a comparison that failed,
        // whoever called the helper: a failed check, not a library's own.
        let of_testing = block
            .frames
            .last()
            .is_some_and(|frame| of_testing_package(&frame.path));
        if raising == Kind::Library && in_answer && !of_testing {
            return LIBRARY_ASSERTION;
        }
        return ASSERTION;
    }
    if kind == "MemoryError" {
        return MEMORY;
    }
    // Before the operating system's types, on the Planner's ruling of
    // 2026-12-24: one the answer raises itself is its logic. Where a call
    // raised first and the answer raised over it, the chain is read at the
    // call's block ([`read_chain`]) and never here.
    if raising == Kind::Answer && source.is_some_and(|source| raises(source, kind)) {
        return ANSWER_RAISED;
    }
    if OS_TYPES.contains(&kind) {
        return OS_ERROR;
    }
    if !in_answer {
        return OUTSIDE_ANSWER;
    }
    if names_double(message) {
        return TEST_DOUBLE;
    }
    if raising == Kind::Test {
        return DOUBLE_RAISED;
    }
    if (kind == "ImportError" || kind == "ModuleNotFoundError")
        && (message.starts_with("No module named ") || message.starts_with("cannot import name "))
    {
        return IMPORT_NAME;
    }
    if kind == "TypeError" || kind == "AttributeError" {
        if message.contains("NoneType") {
            return NONE_VALUE;
        }
        if holds(&SIGNATURE_FORMS) && own_callee(message, own, source) {
            return OWN_NAME;
        }
        if kind == "AttributeError"
            && raising == Kind::Answer
            && source.is_some_and(|source| attribute_of_self(message, source))
        {
            return ATTRIBUTE_OF_SELF;
        }
        if holds(&SIGNATURE_FORMS) {
            return SIGNATURE;
        }
    }
    if kind == "AttributeError" {
        if message.starts_with("module '") && message.contains("' has no attribute ") {
            return ATTRIBUTE_OF_MODULE;
        }
        if message.starts_with("type object '") && message.contains("' has no attribute ") {
            return ATTRIBUTE_OF_TYPE;
        }
        let receiver = message.strip_prefix('\'').and_then(|rest| {
            rest.find("' object has no attribute ")
                .map(|at| &rest[..at])
        });
        return match receiver {
            Some(receiver) if VALUE_BUILTINS.contains(&receiver) => ATTRIBUTE_OF_VALUE,
            Some(_) => ATTRIBUTE_OF_OBJECT,
            None => ATTRIBUTE_UNREAD,
        };
    }
    if kind == "TypeError" {
        if raising != Kind::Library && holds(&OPERATOR_FORMS) {
            return VALUE_TYPE;
        }
        return ARGUMENT_TYPE;
    }
    if kind == "NameError" || kind == "UnboundLocalError" {
        return NAME_UNDEFINED;
    }
    if VALUE_TYPES.contains(&kind) {
        return if raising == Kind::Library {
            VALUE_IN_LIBRARY
        } else {
            VALUE_IN_ANSWER
        };
    }
    UNREAD_TYPE
}

/// A task's class under one combining order, and the row that gave it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Sorted {
    pub class: &'static str,
    pub rule: &'static str,
    /// The exception's type, where a traceback gave the row and was parsed.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raised_in: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub in_answer: Option<bool>,
}

impl Sorted {
    /// By a row no parsed traceback gave.
    fn by(row: Row) -> Self {
        Sorted {
            class: row.class.name(),
            rule: row.rule,
            kind: None,
            raised_in: None,
            in_answer: None,
        }
    }

    /// The first class of an order that a traceback read holds, by the row
    /// of the first of them in that class.
    fn first_of(order: [Class; 5], read: &[Read]) -> Self {
        let first = order
            .into_iter()
            .find_map(|class| read.iter().find(|one| one.row.class == class))
            .expect("a traceback row's class is one each order names");
        let mut sorted = Sorted::by(first.row);
        if let Some((kind, raised_in, in_answer)) = &first.seen {
            sorted.kind = Some(kind.clone());
            sorted.raised_in = Some(raised_in);
            sorted.in_answer = Some(*in_answer);
        }
        sorted
    }
}

/// A count of tasks under each combining order, side by side.
#[derive(Serialize)]
struct Both {
    all: usize,
    any: usize,
}

impl Both {
    fn of(tasks: &[Task], holds: impl Fn(&Sorted) -> bool) -> Self {
        Both {
            all: tasks.iter().filter(|task| holds(&task.all)).count(),
            any: tasks.iter().filter(|task| holds(&task.any)).count(),
        }
    }
}

/// One task's line of the answer.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Task {
    /// Always `task`, telling this line from a count.
    pub line: &'static str,
    pub task_id: String,
    pub status: String,
    /// The combining row: `status`, `none`, `one`, `agreed` or `precedence`.
    pub combined: &'static str,
    /// The class under [`ALL_ORDER`].
    pub all: Sorted,
    /// The class under [`ANY_ORDER`], which can differ from the other only
    /// where `combined` is `precedence`.
    pub any: Sorted,
    /// The tracebacks read, where any was.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tracebacks: Option<usize>,
    /// How many of them sorted to each class.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub classes: Option<BTreeMap<&'static str, usize>>,
    /// The record's own, carried and never read by a row.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_reason: Option<String>,
}

#[derive(Serialize)]
struct ClassLine {
    line: &'static str,
    class: &'static str,
    tasks: Both,
}

#[derive(Serialize)]
struct RuleLine {
    line: &'static str,
    rule: &'static str,
    class: &'static str,
    tasks: Both,
    tracebacks: usize,
}

#[derive(Serialize)]
struct TotalLine<'a> {
    line: &'static str,
    tasks: usize,
    tracebacks: usize,
    table: &'static str,
    input: &'a RecordRead,
}

/// A file's failed tasks, sorted.
pub struct Sorting {
    pub tasks: Vec<Task>,
    /// The tracebacks each row sorted, by the row's name.
    tracebacks: BTreeMap<&'static str, usize>,
    input: RecordRead,
}

impl Sorting {
    /// The answer's lines, in order: each task, each class, each row, and
    /// the total last.
    pub fn lines(&self) -> Vec<String> {
        let mut lines: Vec<String> = self.tasks.iter().map(text).collect();
        for class in Class::ALL {
            lines.push(text(&ClassLine {
                line: "class",
                class: class.name(),
                tasks: Both::of(&self.tasks, |sorted| sorted.class == class.name()),
            }));
        }
        for row in ROWS {
            lines.push(text(&RuleLine {
                line: "rule",
                rule: row.rule,
                class: row.class.name(),
                tasks: Both::of(&self.tasks, |sorted| sorted.rule == row.rule),
                tracebacks: self.tracebacks.get(row.rule).copied().unwrap_or(0),
            }));
        }
        lines.push(text(&TotalLine {
            line: "total",
            tasks: self.tasks.len(),
            tracebacks: self.tracebacks.values().sum(),
            table: TABLE,
            input: &self.input,
        }));
        lines
    }
}

/// One serialization for every line of the answer.
fn text<T: Serialize>(line: &T) -> String {
    serde_json::to_string(line).expect("a line serializes")
}

fn task_of(row: &Map<String, Value>) -> Result<String, String> {
    match row.get("task_id") {
        Some(Value::String(task)) => Ok(task.clone()),
        // A whole number of 64 bits is written back digit for digit. Any
        // other number is read as a float, which would name another task
        // than the file did.
        Some(Value::Number(number)) if number.is_i64() || number.is_u64() => Ok(number.to_string()),
        Some(Value::Number(_)) => {
            Err("the line's `task_id` is a number that is no whole number of 64 bits".to_string())
        }
        Some(_) => Err("the line's `task_id` is neither a string nor a number".to_string()),
        None => Err("the line carries no `task_id`".to_string()),
    }
}

/// A record's tracebacks, each with its `text` parsed unless it was cut.
fn tracebacks_of(row: &Map<String, Value>) -> Result<Vec<Traceback>, String> {
    let list = row
        .get("tracebacks")
        .and_then(Value::as_array)
        .ok_or("the line carries no `tracebacks` list")?;
    list.iter()
        .enumerate()
        .map(|(index, traceback)| {
            let at = index + 1;
            let object = traceback
                .as_object()
                .ok_or_else(|| format!("traceback {at} is no object"))?;
            let text = object
                .get("text")
                .and_then(Value::as_str)
                .ok_or_else(|| format!("traceback {at} carries no `text` that is a string"))?;
            let cut = object
                .get("cut_bytes")
                .and_then(Value::as_u64)
                .ok_or_else(|| format!("traceback {at} carries no `cut_bytes` that is a count"))?;
            Ok(Traceback {
                cut: cut > 0,
                blocks: if cut > 0 { None } else { parse(text) },
            })
        })
        .collect()
}

/// **One record sorted**: by its status where a status row names it, and by
/// its tracebacks otherwise, combined by the Spec's combining rows. Each
/// traceback read is counted under the row that sorted it.
fn sort_record(
    row: &Map<String, Value>,
    counted: &mut BTreeMap<&'static str, usize>,
) -> Result<Task, String> {
    let task_id = task_of(row)?;
    let status = match row.get("status") {
        Some(Value::String(status)) => status.clone(),
        Some(_) => return Err("the line's `status` is no string".to_string()),
        None => return Err("the line carries no `status`".to_string()),
    };
    let tracebacks = tracebacks_of(row)?;
    let reply_reason = row
        .get("reply_reason")
        .and_then(Value::as_str)
        .map(str::to_string);
    let by_status = if status == "timeout" {
        Some(TIMEOUT)
    } else if status == "no_reply" {
        Some(NO_REPLY)
    } else if SYNTAX_STATUSES.contains(&status.as_str()) {
        Some(SYNTAX)
    } else if status.starts_with("killed:") {
        Some(KILLED)
    } else if status.starts_with("exit:") {
        Some(EXIT)
    } else if status == "fail" || status.starts_with("error:") {
        None
    } else {
        return Err(format!("the table has no row for the status {status:?}"));
    };
    let mut task = Task {
        line: "task",
        task_id,
        status,
        combined: "status",
        all: Sorted::by(by_status.unwrap_or(NO_TRACEBACK)),
        any: Sorted::by(by_status.unwrap_or(NO_TRACEBACK)),
        tracebacks: None,
        classes: None,
        reply_reason,
    };
    if by_status.is_some() {
        return Ok(task);
    }
    // The least line of any frame that is the test's by name, over every
    // traceback of the record that parses.
    let chains = || {
        tracebacks
            .iter()
            .filter_map(|traceback| traceback.blocks.as_deref())
    };
    let least_test_line = chains()
        .flat_map(|blocks| blocks.iter().zip(named_blocks(blocks)))
        .flat_map(|(block, by_name)| block.frames.iter().zip(by_name))
        .filter(|(_, by_name)| *by_name)
        .map(|(frame, _)| frame.line)
        .min();
    // The answer's functions seen: the name of every frame that is the
    // answer's, by which a callee is known as the answer's own.
    let own: BTreeSet<String> = chains()
        .flat_map(|blocks| blocks.iter().zip(chain_kinds(blocks, least_test_line)))
        .flat_map(|(block, kinds)| block.frames.iter().zip(kinds))
        .filter(|(frame, kind)| frame.path == SOLUTION && *kind == Kind::Answer)
        .filter_map(|(frame, _)| frame.function.clone())
        .filter(|function| !function.starts_with('<'))
        .collect();
    let read: Vec<Read> = tracebacks
        .iter()
        .filter_map(|traceback| sort_traceback(traceback, least_test_line, &own))
        .collect();
    for one in &read {
        *counted.entry(one.row.rule).or_default() += 1;
    }
    if read.is_empty() {
        task.combined = "none";
        return Ok(task);
    }
    let held: BTreeSet<Class> = read.iter().map(|one| one.row.class).collect();
    task.all = Sorted::first_of(ALL_ORDER, &read);
    task.any = Sorted::first_of(ANY_ORDER, &read);
    task.combined = match (read.len(), held.len()) {
        (1, _) => "one",
        (_, 1) => "agreed",
        _ => "precedence",
    };
    task.tracebacks = Some(read.len());
    let mut classes = BTreeMap::new();
    for one in &read {
        *classes.entry(one.row.class.name()).or_default() += 1;
    }
    task.classes = Some(classes);
    Ok(task)
}

/// **A failure text sorted, whole or not at all**: a line that cannot be
/// read refuses, naming the file and the line, and nothing is answered for
/// the lines before it. An empty line is passed over, and a file holding no
/// task answers its counts alone.
pub fn sort(path: &Path) -> Result<Sorting, String> {
    let bytes = std::fs::read(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let input = RecordRead::of_bytes(&bytes);
    let text = String::from_utf8(bytes)
        .map_err(|_| format!("{}: the file is not UTF-8", path.display()))?;
    let mut tasks: Vec<Task> = Vec::new();
    let mut seen = BTreeSet::new();
    let mut tracebacks = BTreeMap::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let at = || format!("{} line {}", path.display(), index + 1);
        let value: Value =
            serde_json::from_str(line).map_err(|error| format!("{}: {error}", at()))?;
        let object = value
            .as_object()
            .ok_or_else(|| format!("{}: the line is no object", at()))?;
        let task =
            sort_record(object, &mut tracebacks).map_err(|why| format!("{}: {why}", at()))?;
        if !seen.insert(task.task_id.clone()) {
            return Err(format!("{}: task {} stands twice", at(), task.task_id));
        }
        tasks.push(task);
    }
    Ok(Sorting {
        tasks,
        tracebacks,
        input,
    })
}
