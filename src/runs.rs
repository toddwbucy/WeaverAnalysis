//! conforms: analysis-member-not-read-refuses
//! conforms: analysis-numbers-compare-exactly
//! conforms: analysis-loop-file-matches-by-its-sha256
//! conforms: analysis-laid-loops-match-by-their-sha256
//!
//! Two serving runs compared, per `weaver-analysis-Spec` section 5 as of
//! 2026-12-02: two loads in one record, or one run from each of two
//! records.
//!
//! **What was put in is read before what came out.** Each run's `load`
//! names the loop that composed it and each measurement the weights it ran
//! on. Each generation's `model.request` carries the rendered prompt and the
//! sampling it was drawn under. Two runs that differ in any of those were
//! asked different questions, so the comparison refuses, naming what
//! differs, before it reads a single entropy. That is `capture::compare`'s
//! discipline carried to a serving record: a disagreement past the inputs
//! is then the model's, and nothing else's.
//!
//! **A loop file is matched by its sha256 and never by its path**, as of
//! 2026-12-24 on the operator's approval of that date. Same bytes is the
//! stronger test, and two agents of one loop each keep it under their own
//! folder. So where both composers name a sum the `file` is set aside and
//! every other member has to agree, whether a `file` stands beside the sum
//! or none does; a `file` with no sum beside it refuses, since a path does
//! not stand for bytes that are not named; a `sha256` that is no sum
//! refuses, named; a composer that is no object refuses, named; and a pair
//! that does not name a sum on both sides compares whole, as before.
//! `capture::compare` holds the same rule, and both read the member by
//! `capture::Sum`.
//!
//! **Every loop a load laid is compared too**, as of 2026-12-24 on the
//! planning seat's ruling of that date, after the composer: matched by its
//! name and compared by its sha256, by the one reading both verbs hold
//! (`capture::Laid`) and in the words `capture::same_laid` says for both.
//!
//! **The entropies compare as the record spelled them.** Each value is
//! held as its own JSON text, never parsed to a float, so two spellings are
//! equal only where they are the same bytes. A parse would fold two
//! spellings of one float together, and a parse to `f32` would fold two
//! `f64` values together. Either would let this comparison call equal what
//! the record did not write equal.
//!
//! **Nothing is truncated.** Paired generations walk in landing order, and
//! a run holding more generations than the other refuses, naming both
//! counts. A run that measured no entropy refuses rather than comparing
//! nothing and calling it equal.
//!
//! **A member that is there and does not read refuses**, as of 2026-12-24:
//! the composer, a rendered prompt, a sampling, a weights hash, the
//! entropies, the drawn tokens, or the payload that holds one. Each read as
//! absent until that date, and two absences compare, so two runs of two
//! loops were called identical. `capture::read` holds the reading and the
//! sentence for both verbs.

use std::collections::BTreeMap;

use serde_json::value::RawValue;

use crate::capture::{Composer, File, Laid, Parted, Provenance, Sum, member, parted, same_laid};
use crate::exact::{Json, Members};
use crate::lost::{Losses, Short};
use crate::record::{Event, value_at};
use crate::stream::{Reader, Step};

/// One run as this comparison reads it: its loop, and its generations in
/// landing order.
#[derive(Debug, Default)]
pub struct Held {
    pub run: String,
    pub loaded: bool,
    /// Whether a `load` stood after another, or after a generation, so what the
    /// run ran on cannot be told of it as one.
    pub misplaced: bool,
    /// The `load` event's `composer`, as the record spelled it.
    pub composer: Option<Box<RawValue>>,
    /// The loops the `load` laid, as `capture::Laid` reads its `loops`.
    pub laid: Laid,
    /// Whether the state member stood, where the `load` says so.
    pub state_member: Option<bool>,
    pub generations: Vec<Generation>,
    /// The first member of the run that is there and did not read
    /// (`capture::read`), as the close of the refusal that names it.
    pub not_read: Option<String>,
    /// Where the run's state stopped receiving its events.
    pub losses: Losses,
}

/// One generation: the request it was asked under and what it measured.
#[derive(Debug, Default)]
pub struct Generation {
    pub turn: Option<String>,
    pub requested: bool,
    /// The outputs since its request. A second is another generation's, whose
    /// request is not held, so what is measured next is not this one's.
    outputs: usize,
    pub rendered: Option<String>,
    pub sampling: Option<Members>,
    pub measured: bool,
    pub weights_hash: Option<String>,
    /// Each entropy's own JSON text, in position order.
    pub entropies: Option<Vec<Box<RawValue>>>,
    pub tokens: Option<Vec<u32>>,
}

/// A record's runs, gathered on the drain, in the order each first landed.
#[derive(Debug, Default)]
pub struct Collector {
    pub runs: Vec<Held>,
    index: BTreeMap<String, usize>,
    opening: Option<String>,
}

impl Collector {
    /// Drops the prompt and the numbers of a run's last generation, for a
    /// reader that asks only what the run stood on.
    pub(crate) fn forget_texts(&mut self, run: &str) {
        let held = self.index.get(run).map(|at| &mut self.runs[*at]);
        if let Some(last) = held.and_then(|held| held.generations.last_mut()) {
            (last.rendered, last.entropies, last.tokens) = (None, None, None);
        }
    }

    fn held(&mut self, run: &str) -> &mut Held {
        let at = *self.index.entry(run.to_string()).or_insert_with(|| {
            self.runs.push(Held {
                run: run.to_string(),
                ..Held::default()
            });
            self.runs.len() - 1
        });
        &mut self.runs[at]
    }

    /// The generation a request or a measurement in `turn` belongs to: the
    /// run's last, where it is still open in the same turn, else a new one.
    fn open<'a>(held: &'a mut Held, turn: &Option<String>, by_request: bool) -> &'a mut Generation {
        let reuse = held.generations.last().is_some_and(|g| {
            &g.turn == turn && !g.measured && g.outputs < 2 && !(by_request && g.requested)
        });
        if !reuse {
            held.generations.push(Generation {
                turn: turn.clone(),
                ..Generation::default()
            });
        }
        held.generations.last_mut().expect("a generation stands")
    }
}

impl Reader for Collector {
    fn event(&mut self, event: &Event) -> Step {
        use crate::capture::read;
        let envelope = &event.envelope;
        if self.opening.is_none() {
            self.opening = Some(envelope.kind.clone());
            if envelope.kind == "replay.opened" {
                return Step::Refuse(
                    "compare-runs reads serving records; a diagnostic record compares with compare"
                        .to_string(),
                );
            }
        }
        let payload = event.payload.as_deref();
        let member = |key: &str| payload.and_then(|p| value_at(p, key));
        let turn = envelope.turn.clone();
        let held = self.held(&envelope.run);
        held.losses
            .observe(&envelope.kind, turn.as_deref(), &envelope.sequence, payload);
        match envelope.kind.as_str() {
            "load" => {
                held.misplaced = held.loaded || !held.generations.is_empty();
                if held.loaded {
                    return Step::Refuse(format!("run {} has a repeated load", envelope.run));
                }
                if !held.generations.is_empty() {
                    return Step::Refuse(format!("run {} has a late load", envelope.run));
                }
                held.loaded = true;
                // **A composer that is there and does not read is noted**,
                // as of 2026-12-24, and so is each member below: until that
                // date each read as absent, and two absences compared.
                let _ = read::<Json>(event, "composer", &mut held.not_read);
                held.composer = member("composer")
                    .filter(|v| v.get() != "null")
                    .map(RawValue::to_owned);
                held.state_member =
                    read::<Option<bool>>(event, "state_member", &mut held.not_read).flatten();
                held.laid = Laid::of(read::<Json>(event, "loops", &mut held.not_read).as_ref());
            }
            "model.request" => {
                let not_read = &mut held.not_read;
                let rendered = read::<Option<_>>(event, "rendered", not_read).flatten();
                // Read as an object first, so one that is none refuses in
                // the words it did, and then with its numbers whole.
                let sampling = read::<Option<serde_json::Map<String, serde_json::Value>>>(
                    event, "sampling", not_read,
                )
                .flatten()
                .and_then(|_| read::<Json>(event, "sampling", not_read))
                .and_then(|sampling| sampling.as_object().cloned());
                let generation = Collector::open(held, &turn, true);
                generation.requested = true;
                generation.rendered = rendered;
                generation.sampling = sampling;
            }
            // An output alone opens none: a decode that failed leaves one with
            // no request and no measurement.
            "model.output" => {
                if let Some(last) = held.generations.last_mut() {
                    last.outputs += 1;
                }
            }
            "model.measurement" => {
                let not_read = &mut held.not_read;
                let weights_hash = read::<Option<_>>(event, "weights_hash", not_read).flatten();
                let entropies = read::<Option<_>>(event, "entropies", not_read).flatten();
                let tokens = read::<Option<_>>(event, "output_tokens", not_read).flatten();
                let generation = Collector::open(held, &turn, false);
                generation.measured = true;
                generation.weights_hash = weights_hash;
                generation.entropies = entropies;
                generation.tokens = tokens;
            }
            _ => {}
        }
        Step::Continue
    }
}

/// What a comparison of two runs answers.
#[derive(Debug, Clone, PartialEq)]
pub enum RunComparison {
    /// Every paired value equal as spelled, with the counts compared.
    Identical {
        generations: usize,
        entropies: usize,
    },
    /// The first disagreement past identical inputs, named by where it sits.
    Diverged(Divergence),
    /// The two runs were asked different questions, or one holds nothing
    /// to compare. Never a verdict.
    Incomparable { detail: String },
}

/// Where two runs first part.
#[derive(Debug, Clone, PartialEq)]
pub struct Divergence {
    /// The generation's index, zero-based, in each run's landing order.
    pub generation: usize,
    pub turn: Option<String>,
    /// The right run's turn, where it names its generation otherwise.
    pub right_turn: Option<String>,
    /// The position within the generation, where the divergence is at one.
    pub ordinal: Option<usize>,
    /// What parted: `entropies`, `output_tokens`, `entropies.count`, or
    /// `sampling.generation_seed`.
    pub member: String,
    /// Each side's value as the record spelled it.
    pub left: String,
    pub right: String,
}

/// What to say where two runs part at these turns and a side's state was short
/// there, per `weaver-analysis-Spec` section 16. **It moves no verdict**: the
/// runs then differed in what they could find, and maybe in nothing else.
pub fn short_there(left: (&Held, Option<&str>), right: (&Held, Option<&str>)) -> Option<String> {
    let side = |name: &str, (held, turn): (&Held, Option<&str>)| {
        let was = match held.losses.short(turn?)? {
            Short::Yes => "was",
            Short::Unknown => "may have been",
        };
        Some(format!("the {name} run's state {was} short"))
    };
    let sides: Vec<String> = [side("left", left), side("right", right)]
        .into_iter()
        .flatten()
        .collect();
    (!sides.is_empty()).then(|| {
        format!(
            "{} there, so the two may differ in what they could find",
            sides.join(" and ")
        )
    })
}

fn refuse(detail: String) -> RunComparison {
    RunComparison::Incomparable { detail }
}

/// The run's one weights hash, or why it has none.
pub(crate) fn weights_of(held: &Held) -> Result<&str, String> {
    let mut found: Option<&str> = None;
    for generation in &held.generations {
        if let Some(hash) = generation.weights_hash.as_deref() {
            if found.is_some_and(|held| held != hash) {
                return Err(format!("run {} disagrees on its weights hash", held.run));
            }
            found = Some(hash);
        }
    }
    found.ok_or_else(|| format!("run {} names no weights hash", held.run))
}

/// The declared sampling: the block less its per-generation derived seed,
/// which `weaver-spu-Spec` section 8.5 derives from the declared one.
pub(crate) fn declared(sampling: &Members) -> BTreeMap<&str, &Json> {
    sampling
        .iter()
        .filter(|(key, _)| key.as_str() != "generation_seed")
        .map(|(key, value)| (key.as_str(), value))
        .collect()
}

/// A run's composer as parsed, where its `load` named one.
fn composer_of(held: &Held) -> Option<Json> {
    held.composer
        .as_ref()
        .and_then(|raw| Json::read(raw.get()).ok())
}

/// The bytes a composer names for its loop file: its `sha256`, where that
/// is a sum as [`Sum::of`] reads one. Anything else names no bytes.
fn sum_of(composer: &Composer) -> Option<&str> {
    match Sum::of(composer.get("sha256")) {
        Sum::Named(sum) => Some(sum),
        Sum::None | Sum::Other(_) => None,
    }
}

/// The path a composer names for its loop file, as the record spelled it:
/// its `file`, where that is a string, as [`File::of`] reads one. Anything
/// else names no path.
fn file_of(composer: &Composer) -> Option<&str> {
    match File::of(composer.get("file")) {
        File::Named(path) => Some(path),
        File::None | File::Other(_) => None,
    }
}

/// A path as a refusal spells it: as JSON, quoted.
fn quoted(path: &str) -> String {
    serde_json::json!(path).to_string()
}

/// Why two runs are not taken for one loop's, with the sentence that says so.
pub(crate) enum Unmatched {
    /// A composer does not name its loop's bytes, so nothing is known of the two.
    NotNamed(String),
    /// The two loops are not one.
    Differ(String),
}

/// Whether one loop composed both runs, per `weaver-analysis-Spec` section
/// 5 as of 2026-12-24, or the sentence that says why not.
///
/// **The loop file's sha256 decides, and its path decides nothing.** Where
/// both composers name a sum, the sums have to agree and so has every
/// member but `file`, `binary` and any member this crate does not know
/// among them: the path is where an agent keeps the loop, and nothing else
/// in a composer is known to be that. A sum decides with no `file` beside
/// it, as it does in `capture::compare`. **A path never stands for bytes
/// that are not named**: a composer naming a `file` and no sum refuses, on
/// either side, though the other names the same path. **A `sha256` that is
/// no sum refuses too, named as spelled**, with a `file` beside it or none:
/// it is not 64 lower-case hexadecimal characters, so nothing this crate
/// knows wrote it, and two of one spelling are not matched on it. **A `file`
/// that is no string refuses the same way**, named as spelled, with a sum
/// beside it or none ([`File::of`]). **A composer that is no object
/// refuses too**, named as spelled ([`Provenance::no_object`]), ahead of
/// any member. A pair that does not name a sum on both sides, two compiled
/// loops among them, compares whole as it did before that date.
pub(crate) fn same_loop(left: &Held, right: &Held) -> Result<(), Unmatched> {
    fn raw(held: &Held) -> &str {
        held.composer.as_ref().map_or("", |raw| raw.get())
    }
    let (a, b) = (composer_of(left), composer_of(right));
    // The sentence of 2026-12-02, kept where no sum is named on both sides:
    // nothing there says the two composers read one file's bytes.
    let whole = || {
        format!(
            "the composers differ: {} composed the left run and {} the right, so the prompts are two loops'",
            raw(left),
            raw(right)
        )
    };
    // **A composer that is no object refuses, named**, on the Planner's
    // ruling of 2026-12-24, in the words `capture::compare` says it in:
    // until that date two of them were matched whole, and two alike
    // compared.
    for (held, composer) in [(left, &a), (right, &b)] {
        if let Some(spelled) = composer.as_ref().and_then(Provenance::no_object) {
            return Err(Unmatched::NotNamed(format!(
                "run {}'s {}",
                held.run,
                Provenance::no_object_refusal(&spelled)
            )));
        }
    }
    let (Some(l), Some(r)) = (
        a.as_ref().and_then(Json::as_object),
        b.as_ref().and_then(Json::as_object),
    ) else {
        return if a == b {
            Ok(())
        } else {
            Err(Unmatched::Differ(whole()))
        };
    };
    for (held, composer) in [(left, l), (right, r)] {
        if let Sum::Other(spelled) = Sum::of(composer.get("sha256")) {
            return Err(Unmatched::NotNamed(format!(
                "run {}'s composer names the sha256 {spelled}, which is not 64 lowercase hexadecimal characters, so the bytes of its loop are not named",
                held.run
            )));
        }
        if let File::Other(spelled) = File::of(composer.get("file")) {
            let why = format!("run {}'s {}", held.run, File::refusal(&spelled));
            return Err(Unmatched::NotNamed(why));
        }
        if let Some(file) = file_of(composer)
            && sum_of(composer).is_none()
        {
            return Err(Unmatched::NotNamed(format!(
                "run {}'s composer names the file {} and no sha256, so the bytes of its loop are not named and a path does not stand for them",
                held.run,
                quoted(file)
            )));
        }
    }
    // **The rule is `capture::parted`, which `capture::compare` asks too**,
    // as of 2026-12-24, so the two verbs cannot part on whether one loop
    // composed both. The sentences are this verb's, as they were.
    match parted(l, r) {
        None => Ok(()),
        Some(Parted::Whole) => Err(Unmatched::Differ(whole())),
        Some(Parted::Sums {
            left: left_sum,
            right: right_sum,
        }) => {
            let at = |composer: &Composer| {
                file_of(composer).map_or_else(
                    || "with no path named".to_string(),
                    |file| format!("at {}", quoted(file)),
                )
            };
            Err(Unmatched::Differ(format!(
                "the loops differ: sha256 {left_sum} names the left run's loop file {} and sha256 {right_sum} the right's {}, so the prompts are two loops'",
                at(l),
                at(r)
            )))
        }
        Some(Parted::Member { key, left, right }) => Err(Unmatched::Differ(format!(
            "the composers differ at {key}: {} on the left run and {} on the right, over one loop file by its sha256, so the prompts are two composers'",
            member(left),
            member(right)
        ))),
    }
}

/// The two paths one loop file's bytes stood at, for the verdict line of a
/// pair `compare_runs` did not refuse: the sum both composers name, and the
/// `file` of each side that names one, as its record spelled it. None where
/// the two name one path, or neither names a path, or no sum, so a reading
/// of two runs of one folder is as it was before 2026-12-24.
pub fn loop_file(left: &Held, right: &Held) -> Option<serde_json::Value> {
    let (a, b) = (composer_of(left)?, composer_of(right)?);
    let (l, r) = (a.as_object()?, b.as_object()?);
    let sum = sum_of(l).filter(|sum| sum_of(r) == Some(*sum))?;
    if file_of(l) == file_of(r) {
        return None;
    }
    let mut member = serde_json::Map::new();
    member.insert("sha256".into(), sum.into());
    for (side, composer) in [("left", l), ("right", r)] {
        if let Some(file) = file_of(composer) {
            member.insert(side.into(), file.into());
        }
    }
    Some(member.into())
}

/// Two runs compared: inputs first, then the entropies as spelled.
pub fn compare_runs(left: &Held, right: &Held) -> RunComparison {
    for held in [left, right] {
        if !held.loaded {
            return refuse(format!(
                "run {} has no load, so the loop that composed it cannot be known",
                held.run
            ));
        }
        // **A member that is there and did not read refuses, naming the
        // run**, per `weaver-analysis-Spec` section 5 as of 2026-12-24, on
        // the planning seat's ruling of that date, in the words
        // `capture::compare` says it in: what the run holds there is not
        // known, so neither a match nor a difference past it is the runs'.
        // It is asked before the composer, since a `load` whose payload
        // did not read names none.
        if let Some(close) = &held.not_read {
            return refuse(format!("run {}'s {close}", held.run));
        }
        if held.composer.is_none() {
            return refuse(format!(
                "run {}'s load names no composer, so the loop that composed it cannot be known",
                held.run
            ));
        }
    }
    if let Err(Unmatched::NotNamed(why) | Unmatched::Differ(why)) = same_loop(left, right) {
        return refuse(why);
    }
    // **Every loop the two loads laid is compared, after the composer**, per
    // `weaver-analysis-Spec` section 5 as of 2026-12-24 on the planning
    // seat's ruling of that date, by the reading and in the words
    // `capture::compare` holds: a `loops` this crate does not read refuses
    // naming its run, the left first, and then the two lists have to agree.
    let whose = |held: &Held| format!("run {}'s", held.run);
    let laid = match (
        left.laid.loops(&whose(left)),
        right.laid.loops(&whose(right)),
    ) {
        (Ok(l), Ok(r)) => same_laid(l, r, "run"),
        (Err(why), _) | (_, Err(why)) => Err(why),
    };
    if let Err(why) = laid {
        return refuse(why);
    }
    // **The state member stood for both runs or for neither**, per
    // `weaver-analysis-Spec` section 5 as of 2026-12-26, on the Planner's
    // ruling of 2026-12-24 (issue #56), in the words `capture::compare` says
    // it in. A `load` beside one that says, and that does not say itself, is
    // refused too: what it did is not known. Two that do not say compare.
    if left.state_member != right.state_member {
        let sides = |stands: bool| {
            if stands {
                ("left", "right")
            } else {
                ("right", "left")
            }
        };
        let (stood, not) = sides(left.state_member == Some(true));
        let (says, mute) = sides(left.state_member.is_some());
        return refuse(
            if left.state_member.is_some() && right.state_member.is_some() {
                format!(
                    "the state member stood for the {stood} run and not the {not}, so one session's past reached a prompt the other's did not"
                )
            } else {
                format!(
                    "the {says} run's load says whether the state member stood and the {mute} run's does not, so whether one session's past reached both runs' prompts cannot be known"
                )
            },
        );
    }
    let (weights_left, weights_right) = match (weights_of(left), weights_of(right)) {
        (Ok(l), Ok(r)) => (l, r),
        (Err(why), _) | (_, Err(why)) => return refuse(why),
    };
    if weights_left != weights_right {
        return refuse(format!(
            "the weights differ: {weights_left} on the left and {weights_right} on the right"
        ));
    }

    let paired = || left.generations.iter().zip(&right.generations).enumerate();
    let at = |index: usize, g: &Generation| {
        format!(
            "generation {index} (turn {})",
            g.turn.as_deref().unwrap_or("none")
        )
    };

    // **Inputs that no output can move are read for every generation first**:
    // each paired generation's request and measurement, its declared
    // sampling, and whether it measured entropies on both sides. A refusal
    // here stands whatever a later walk would have found. The rendered prompt
    // is not among them: a later turn's delta can carry an earlier
    // generation's output back in, through a tool result or the loop's own
    // composition, so it is read at its generation, after every earlier
    // generation agreed.
    let mut evidence = false;
    for (index, (l, r)) in paired() {
        if !l.requested || !r.requested {
            return refuse(format!("{} has no model.request on one side", at(index, l)));
        }
        if !l.measured || !r.measured {
            return refuse(format!(
                "{} has no model.measurement on one side",
                at(index, l)
            ));
        }
        match (&l.sampling, &r.sampling) {
            (Some(ls), Some(rs)) => {
                let (ld, rd) = (declared(ls), declared(rs));
                let keys: std::collections::BTreeSet<&str> =
                    ld.keys().chain(rd.keys()).copied().collect();
                if let Some(key) = keys.into_iter().find(|k| ld.get(k) != rd.get(k)) {
                    return refuse(format!(
                        "{}: the sampling differs at sampling.{key}: {} on the left, {} on the right",
                        at(index, l),
                        member(ld.get(key).copied()),
                        member(rd.get(key).copied())
                    ));
                }
            }
            (None, None) => {}
            _ => {
                return refuse(format!("{}: one side carries no sampling", at(index, l)));
            }
        }
        match (&l.entropies, &r.entropies) {
            (Some(le), Some(re)) => evidence |= !le.is_empty() && !re.is_empty(),
            (None, None) => {}
            _ => {
                return refuse(format!(
                    "{}: one side measured entropies and the other did not",
                    at(index, l)
                ));
            }
        }
    }
    if !evidence {
        return refuse("neither run measured an entropy, so there is nothing to compare".into());
    }

    let mut entropies = 0;
    for (index, (l, r)) in paired() {
        match (&l.rendered, &r.rendered) {
            (Some(lr), Some(rr)) if lr != rr => {
                let offset = lr
                    .chars()
                    .zip(rr.chars())
                    .take_while(|(x, y)| x == y)
                    .count();
                let short = short_there((left, l.turn.as_deref()), (right, r.turn.as_deref()));
                return refuse(format!(
                    "{}: the rendered prompts differ from character {offset}{}",
                    at(index, l),
                    short.map_or(String::new(), |short| format!("; {short}"))
                ));
            }
            (Some(_), Some(_)) | (None, None) => {}
            _ => {
                return refuse(format!(
                    "{}: one side carries no rendered prompt",
                    at(index, l)
                ));
            }
        }
        let diverged = |ordinal: Option<usize>, member: &str, left: String, right: String| {
            RunComparison::Diverged(Divergence {
                generation: index,
                turn: l.turn.clone(),
                right_turn: (r.turn != l.turn).then(|| r.turn.clone()).flatten(),
                ordinal,
                member: member.to_string(),
                left,
                right,
            })
        };
        let seed = |s: &Option<Members>| s.as_ref().and_then(|m| m.get("generation_seed")).cloned();
        let (ls, rs) = (seed(&l.sampling), seed(&r.sampling));
        if ls != rs {
            return diverged(
                None,
                "sampling.generation_seed",
                member(ls.as_ref()),
                member(rs.as_ref()),
            );
        }
        let (le, re): (&[Box<RawValue>], &[Box<RawValue>]) = (
            l.entropies.as_deref().unwrap_or(&[]),
            r.entropies.as_deref().unwrap_or(&[]),
        );
        let (lt, rt) = (l.tokens.as_deref(), r.tokens.as_deref());
        let token = |t: Option<&[u32]>, ordinal: usize| t.and_then(|t| t.get(ordinal)).copied();
        let show = |t: Option<u32>| t.map_or("absent".to_string(), |t| t.to_string());
        let both = le.len().min(re.len());
        for ordinal in 0..both {
            if le[ordinal].get() != re[ordinal].get() {
                return diverged(
                    Some(ordinal),
                    "entropies",
                    le[ordinal].get().to_string(),
                    re[ordinal].get().to_string(),
                );
            }
            entropies += 1;
            if token(lt, ordinal) != token(rt, ordinal) {
                return diverged(
                    Some(ordinal),
                    "output_tokens",
                    show(token(lt, ordinal)),
                    show(token(rt, ordinal)),
                );
            }
        }
        if le.len() != re.len() {
            return diverged(
                Some(both),
                "entropies.count",
                le.len().to_string(),
                re.len().to_string(),
            );
        }
        // **Every drawn token is accounted for**, those past the entropy
        // vector too: a token with no entropy beside it is still evidence,
        // and an identical verdict that skipped it would be over less than
        // the record holds.
        let drawn = lt.map_or(0, <[u32]>::len).max(rt.map_or(0, <[u32]>::len));
        for ordinal in both..drawn {
            if token(lt, ordinal) != token(rt, ordinal) {
                return diverged(
                    Some(ordinal),
                    "output_tokens",
                    show(token(lt, ordinal)),
                    show(token(rt, ordinal)),
                );
            }
        }
    }
    if left.generations.len() != right.generations.len() {
        return refuse(format!(
            "the runs hold {} and {} generations, and the first {} agree",
            left.generations.len(),
            right.generations.len(),
            left.generations.len().min(right.generations.len())
        ));
    }
    if entropies == 0 {
        return refuse("neither run measured an entropy, so there is nothing to compare".into());
    }
    RunComparison::Identical {
        generations: left.generations.len(),
        entropies,
    }
}
