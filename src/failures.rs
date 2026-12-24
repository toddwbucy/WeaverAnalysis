//! The failure sort, per `weaver-analysis-Spec` section 10 as of 2026-12-24:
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
pub const TABLE: &str = "2026-12-24";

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

/// **The combining order**: a task whose tracebacks sort to more than one
/// class takes the first of these that any of them holds. A wrong library
/// call is last, so a task is one only where every traceback read is one:
/// that is the task a lookup of the library's documents could turn by
/// itself, and any other failure leaves it failing when every call is
/// mended. A limit comes first, since it ended the run; a settled fault of
/// the answer's logic comes before a refusal of the test's world; and a
/// failure that was read comes before one that was not.
pub const PRECEDENCE: [Class; 5] = [
    Class::Limit,
    Class::WrongLogic,
    Class::Environment,
    Class::Unsorted,
    Class::WrongLibraryCall,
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
const OS_ERROR: Row = row("os-error", Class::Environment);
const ANSWER_RAISED: Row = row("answer-raised", Class::WrongLogic);
const OUTSIDE_ANSWER: Row = row("outside-answer", Class::WrongLogic);
const TEST_DOUBLE: Row = row("test-double", Class::Environment);
const DOUBLE_RAISED: Row = row("double-raised", Class::WrongLogic);
const IMPORT_NAME: Row = row("import-name", Class::WrongLibraryCall);
const NONE_VALUE: Row = row("none-value", Class::WrongLogic);
const OWN_NAME: Row = row("own-name", Class::WrongLogic);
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
// The rows for what was not there to read.
const NO_TRACEBACK: Row = row("no-traceback", Class::Unsorted);
const TRACEBACK_CUT: Row = row("traceback-cut", Class::Unsorted);
const TRACEBACK_UNREAD: Row = row("traceback-unread", Class::Unsorted);

/// Every row, in the Spec's order: the answer writes one `rule` line for
/// each, so a row that sorts nothing is seen beside one that sorts nearly
/// everything.
pub const ROWS: [Row; 31] = [
    TIMEOUT,
    NO_REPLY,
    SYNTAX,
    KILLED,
    EXIT,
    LIBRARY_ASSERTION,
    ASSERTION,
    MEMORY,
    OS_ERROR,
    ANSWER_RAISED,
    OUTSIDE_ANSWER,
    TEST_DOUBLE,
    DOUBLE_RAISED,
    IMPORT_NAME,
    NONE_VALUE,
    OWN_NAME,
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

/// The statements that open a line another statement can follow after a
/// colon, so `if not rows: raise ValueError(...)` is read as the `raise`
/// it is.
const COMPOUND_OPENERS: [&str; 10] = [
    "if ", "elif ", "else:", "except ", "except:", "for ", "while ", "with ", "try:", "finally:",
];

/// The places Python names a type in a message, as what stands before the
/// name and what after it: a test's double is told by a type whose name
/// holds `Mock` in one of them, and by nothing else that holds the word.
/// The bare `not <name>` is read only where the name ends the message, as
/// it does in Python's own, so a sentence that goes on is none.
const DOUBLE_FORMS: [(&str, &str); 5] = [
    ("'", "' object"),
    ("not '", "'"),
    ("instances of '", "'"),
    (" and '", "'"),
    ("<", " "),
];
const DOUBLE_AT_END: &str = "not ";

/// The path parts that say a file is of a testing package: the standard
/// library's, and the ones libraries ship beside their own code.
const TESTING_PARTS: [&str; 3] = ["/unittest/", "/testing/", "/_testing/"];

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
/// form for a worker's traceback.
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
                return headed.then_some(blocks);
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
/// since an answer may name its own helper `check` or `test_port`.
fn named_tests(frames: &[Frame]) -> Vec<bool> {
    let mut other = false;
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

/// **Each frame's kind.** `solution.py` holds the answer and then the
/// tests, and the record does not say where the tests begin, so a frame
/// there is read by its function's name and then by its line: a function
/// below the record's least test line is the test's own helper. A test's
/// helper above every failing test is read as the answer's, which the Spec
/// states as the limit of this reading.
fn kinds(frames: &[Frame], least_test_line: Option<u64>) -> Vec<Kind> {
    let mut named = None;
    frames
        .iter()
        .zip(named_tests(frames))
        .map(|(frame, by_name)| {
            if frame.path == SOLUTION {
                let function = frame.function.as_deref();
                let kind = match function {
                    None | Some("<module>") => Kind::Answer,
                    Some(_) if by_name => Kind::Test,
                    Some(function) if function.starts_with('<') => {
                        return named.unwrap_or(Kind::Answer);
                    }
                    Some(_) if least_test_line.is_some_and(|least| frame.line > least) => {
                        Kind::Test
                    }
                    Some(_) => Kind::Answer,
                };
                named = Some(kind);
                kind
            } else if frame.path.starts_with("WORK/") || frame.path == "<call>" {
                Kind::Runner
            } else if TESTING_PARTS.iter().any(|part| frame.path.contains(part)) {
                Kind::Test
            } else {
                Kind::Library
            }
        })
        .collect()
}

/// **A source line that is a `raise` statement**: one that opens with it,
/// `raise(...)` included, or that holds it after the colon of a statement
/// that opens the line.
fn raises(source: &str) -> bool {
    let source = source.trim();
    let statement = |rest: &str| rest.is_empty() || rest.starts_with(' ') || rest.starts_with('(');
    if source.strip_prefix("raise").is_some_and(statement) {
        return true;
    }
    COMPOUND_OPENERS
        .iter()
        .any(|opener| source.starts_with(opener))
        && source
            .match_indices(": raise")
            .any(|(at, found)| statement(&source[at + found.len()..]))
}

fn name_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// **A message that names a test's double**: a type whose name holds `Mock`
/// in one of the places Python names a type. The word alone, in a key or a
/// library's own name, says nothing.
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
        (after.is_empty() && before.ends_with(DOUBLE_AT_END))
            || DOUBLE_FORMS
                .iter()
                .any(|(left, right)| before.ends_with(left) && after.starts_with(right))
    })
}

/// **A signature message whose callee is the answer's own**: the name
/// before the first `()` is a function of the answer's seen in the record,
/// or names one before a `<locals>`, which is how a function defined inside
/// it is named.
fn own_callee(message: &str, own: &BTreeSet<String>) -> bool {
    let Some(at) = message.find("()") else {
        return false;
    };
    let callee = message[..at].rsplit(' ').next().unwrap_or("");
    let parts: Vec<&str> = callee.split('.').collect();
    match parts.as_slice() {
        [name] => own.contains(*name),
        parts => parts
            .windows(2)
            .any(|pair| pair[1] == "<locals>" && own.contains(pair[0])),
    }
}

/// **An attribute the answer's own object lacks**: the message is of an
/// object's attribute, and the source line asks `self` for that name, so
/// the object is of the class whose method is running, in the answer's
/// frame.
fn own_attribute(message: &str, source: &str) -> bool {
    const FORM: &str = "' object has no attribute '";
    let Some(name) = message
        .find(FORM)
        .map(|at| &message[at + FORM.len()..])
        .and_then(|rest| rest.find('\'').map(|end| &rest[..end]))
        .filter(|name| !name.is_empty())
    else {
        return false;
    };
    let asked = format!("self.{name}");
    source.match_indices(&asked).any(|(at, found)| {
        let before = source[..at].chars().next_back();
        let after = source[at + found.len()..].chars().next();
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
    let kinds: Vec<Vec<Kind>> = blocks
        .iter()
        .map(|block| kinds(&block.frames, least_test_line))
        .collect();
    // **Which block is read.** The last block is the exception that ended
    // the test. Where the answer raised it by its own `raise`, and the block
    // before opens in the answer's frame, the answer caught that earlier
    // exception and said its own word about it: the earlier one is the
    // failure. Where the last block is no `raise` of the answer's, the
    // answer went on after what it caught and failed anew, and the last
    // block is the failure.
    let raised_by_answer = |at: usize| {
        kinds[at].last() == Some(&Kind::Answer)
            && blocks[at]
                .frames
                .last()
                .and_then(|frame| frame.source.as_deref())
                .is_some_and(raises)
    };
    let mut at = last;
    while at > 0 && raised_by_answer(at) && kinds[at - 1].first() == Some(&Kind::Answer) {
        at -= 1;
    }
    let block = &blocks[at];
    let raising = *kinds[at]
        .last()
        .expect("the block read holds a frame: the last block one of the file's, an earlier one the answer's");
    let in_answer = kinds[last].contains(&Kind::Answer);
    let row = traceback_row(block, raising, in_answer, own);
    Some(Read {
        row,
        seen: Some((block.kind.clone(), raising.name(), in_answer)),
    })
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
        if raising == Kind::Library && in_answer {
            return LIBRARY_ASSERTION;
        }
        return ASSERTION;
    }
    if kind == "MemoryError" {
        return MEMORY;
    }
    if OS_TYPES.contains(&kind) {
        return OS_ERROR;
    }
    let raises = source.is_some_and(raises);
    if raising == Kind::Answer && raises {
        return ANSWER_RAISED;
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
        let own_attribute = kind == "AttributeError"
            && raising == Kind::Answer
            && source.is_some_and(|source| own_attribute(message, source));
        if own_attribute || (holds(&SIGNATURE_FORMS) && own_callee(message, own)) {
            return OWN_NAME;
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

/// One task's line of the answer.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Task {
    /// Always `task`, telling this line from a count.
    pub line: &'static str,
    pub task_id: String,
    pub status: String,
    pub class: &'static str,
    pub rule: &'static str,
    /// The combining row: `status`, `none`, `one`, `agreed` or `precedence`.
    pub combined: &'static str,
    /// The exception's type, where a traceback gave the row and was parsed.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raised_in: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub in_answer: Option<bool>,
    /// The tracebacks read, where any was.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tracebacks: Option<usize>,
    /// How many of them sorted to each class, so the tasks holding any
    /// wrong library call are counted from the answer without a second
    /// sort.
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
    tasks: usize,
}

#[derive(Serialize)]
struct RuleLine {
    line: &'static str,
    rule: &'static str,
    class: &'static str,
    tasks: usize,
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
                tasks: self
                    .tasks
                    .iter()
                    .filter(|task| task.class == class.name())
                    .count(),
            }));
        }
        for row in ROWS {
            lines.push(text(&RuleLine {
                line: "rule",
                rule: row.rule,
                class: row.class.name(),
                tasks: self
                    .tasks
                    .iter()
                    .filter(|task| task.rule == row.rule)
                    .count(),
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
        Some(number @ Value::Number(_)) => Ok(number.to_string()),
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
        class: "",
        rule: "",
        combined: "status",
        kind: None,
        raised_in: None,
        in_answer: None,
        tracebacks: None,
        classes: None,
        reply_reason,
    };
    if let Some(row) = by_status {
        task.class = row.class.name();
        task.rule = row.rule;
        return Ok(task);
    }
    // The least line of any frame that is the test's by name, over every
    // traceback of the record that parses.
    let blocks = || {
        tracebacks
            .iter()
            .filter_map(|traceback| traceback.blocks.as_ref())
            .flatten()
    };
    let least_test_line = blocks()
        .flat_map(|block| block.frames.iter().zip(named_tests(&block.frames)))
        .filter(|(_, by_name)| *by_name)
        .map(|(frame, _)| frame.line)
        .min();
    // The answer's functions seen: the name of every frame that is the
    // answer's, by which a callee is known as the answer's own.
    let own: BTreeSet<String> = blocks()
        .flat_map(|block| {
            block
                .frames
                .iter()
                .zip(kinds(&block.frames, least_test_line))
        })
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
        task.class = NO_TRACEBACK.class.name();
        task.rule = NO_TRACEBACK.rule;
        task.combined = "none";
        return Ok(task);
    }
    let held: BTreeSet<Class> = read.iter().map(|one| one.row.class).collect();
    let class = PRECEDENCE
        .into_iter()
        .find(|class| held.contains(class))
        .expect("a traceback row's class is one the precedence names");
    let first = read
        .iter()
        .find(|one| one.row.class == class)
        .expect("the class is one a traceback holds");
    task.class = class.name();
    task.rule = first.row.rule;
    task.combined = match (read.len(), held.len()) {
        (1, _) => "one",
        (_, 1) => "agreed",
        _ => "precedence",
    };
    if let Some((kind, raised_in, in_answer)) = &first.seen {
        task.kind = Some(kind.clone());
        task.raised_in = Some(raised_in);
        task.in_answer = Some(*in_answer);
    }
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
