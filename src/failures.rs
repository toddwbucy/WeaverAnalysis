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
const ASSERTION: Row = row("assertion", Class::WrongLogic);
const MEMORY: Row = row("memory", Class::Limit);
const OS_ERROR: Row = row("os-error", Class::Environment);
const ANSWER_RAISED: Row = row("answer-raised", Class::WrongLogic);
const OUTSIDE_ANSWER: Row = row("outside-answer", Class::WrongLogic);
const TEST_DOUBLE: Row = row("test-double", Class::Environment);
const DOUBLE_RAISED: Row = row("double-raised", Class::WrongLogic);
const IMPORT_NAME: Row = row("import-name", Class::WrongLibraryCall);
const NONE_VALUE: Row = row("none-value", Class::WrongLogic);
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
pub const ROWS: [Row; 29] = [
    TIMEOUT,
    NO_REPLY,
    SYNTAX,
    KILLED,
    EXIT,
    ASSERTION,
    MEMORY,
    OS_ERROR,
    ANSWER_RAISED,
    OUTSIDE_ANSWER,
    TEST_DOUBLE,
    DOUBLE_RAISED,
    IMPORT_NAME,
    NONE_VALUE,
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

const HEAD: &str = "Traceback (most recent call last):";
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

/// A dotted name of ASCII letters, digits and underscores, none of its
/// parts empty or opening with a digit.
fn dotted_name(text: &str) -> bool {
    !text.is_empty()
        && text.split('.').all(|part| {
            let mut bytes = part.bytes();
            bytes
                .next()
                .is_some_and(|first| first.is_ascii_alphabetic() || first == b'_')
                && bytes.all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        })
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
fn parse(text: &str) -> Option<Vec<Block>> {
    let mut lines: Vec<&str> = text.split('\n').collect();
    while lines.last() == Some(&"") {
        lines.pop();
    }
    let mut blocks = Vec::new();
    let mut at = 0;
    loop {
        if lines.get(at) != Some(&HEAD) {
            return None;
        }
        at += 1;
        let mut frames = Vec::new();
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
        let exception = lines.get(at)?;
        at += 1;
        let (kind, message) = exception.split_once(": ").unwrap_or((exception, ""));
        if !dotted_name(kind) {
            return None;
        }
        blocks.push(Block {
            frames,
            kind: kind.to_string(),
            message: message.to_string(),
        });
        // The rest of the message, to the text's end or the next block.
        loop {
            if at >= lines.len() {
                return Some(blocks);
            }
            if lines[at].is_empty()
                && lines.get(at + 1).is_some_and(|l| CHAINS.contains(l))
                && lines.get(at + 2) == Some(&"")
                && lines.get(at + 3) == Some(&HEAD)
            {
                at += 3;
                break;
            }
            at += 1;
        }
    }
}

/// A function of `solution.py` that is the test's by name.
fn test_function(function: &str) -> bool {
    function.starts_with("test") || TEST_FUNCTIONS.contains(&function)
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
        .map(|frame| {
            if frame.path == SOLUTION {
                let function = frame.function.as_deref();
                let kind = match function {
                    None | Some("<module>") => Kind::Answer,
                    Some(function) if test_function(function) => Kind::Test,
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
            } else if frame.path.contains("/unittest/") {
                Kind::Test
            } else {
                Kind::Library
            }
        })
        .collect()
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

/// **One traceback sorted**, or nothing where it holds no frame of
/// `solution.py` in its last block: that one is the runner's own word that
/// a failure was seen, and sorts nothing.
fn sort_traceback(traceback: &Traceback, least_test_line: Option<u64>) -> Option<Read> {
    if traceback.cut {
        return Some(Read {
            row: TRACEBACK_CUT,
            seen: None,
        });
    }
    let Some(blocks) = &traceback.blocks else {
        return Some(Read {
            row: TRACEBACK_UNREAD,
            seen: None,
        });
    };
    let last = blocks.len() - 1;
    if !blocks[last].frames.iter().any(|f| f.path == SOLUTION) {
        return None;
    }
    let kinds: Vec<Vec<Kind>> = blocks
        .iter()
        .map(|block| kinds(&block.frames, least_test_line))
        .collect();
    // **Which block is read.** An exception is caught in the frame its block
    // opens in, so a block that opens in the answer's frame was caught by
    // the answer, which raised the next while it handled the first: the
    // first is the failure.
    let mut at = last;
    while at > 0 && kinds[at - 1].first() == Some(&Kind::Answer) {
        at -= 1;
    }
    let block = &blocks[at];
    let raising = *kinds[at]
        .last()
        .expect("the block read holds a frame: the last block one of the file's, an earlier one the answer's");
    let in_answer = at < last || kinds[last].contains(&Kind::Answer);
    let row = traceback_row(block, raising, in_answer);
    Some(Read {
        row,
        seen: Some((block.kind.clone(), raising.name(), in_answer)),
    })
}

/// **The traceback rows, in the Spec's order**, the first that fits giving
/// the class.
fn traceback_row(block: &Block, raising: Kind, in_answer: bool) -> Row {
    let kind = block.kind.as_str();
    let message = block.message.as_str();
    let holds = |forms: &[&str]| forms.iter().any(|form| message.contains(form));
    if kind == "AssertionError" {
        return ASSERTION;
    }
    if kind == "MemoryError" {
        return MEMORY;
    }
    if OS_TYPES.contains(&kind) {
        return OS_ERROR;
    }
    let raises = block
        .frames
        .last()
        .and_then(|frame| frame.source.as_deref())
        .map(str::trim)
        .is_some_and(|source| source == "raise" || source.starts_with("raise "));
    if raising == Kind::Answer && raises {
        return ANSWER_RAISED;
    }
    if !in_answer {
        return OUTSIDE_ANSWER;
    }
    if message.contains("Mock") {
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
        Some(other) => Ok(other.to_string()),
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
    let least_test_line = tracebacks
        .iter()
        .filter_map(|traceback| traceback.blocks.as_ref())
        .flatten()
        .flat_map(|block| &block.frames)
        .filter(|frame| {
            frame.path == SOLUTION && frame.function.as_deref().is_some_and(test_function)
        })
        .map(|frame| frame.line)
        .min();
    let read: Vec<Read> = tracebacks
        .iter()
        .filter_map(|traceback| sort_traceback(traceback, least_test_line))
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
