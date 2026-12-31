//! conforms: analysis-writes-no-record
//! conforms: analysis-one-preload-per-run
//!
//! The diagnostic consumer, per `weaver-analysis-PRD`: a crate outside the
//! agent boundary that parses the operator's record, derives the diagnostic
//! declaration from it, preloads what the parse projects, and reads the
//! diagnostic-trace the run produced, gating every reading on the outcome
//! the record states. One module per obligation, re-exported here, per
//! `weaver-analysis-Spec` section 1.
//!
//! **It writes no record and nothing it produces reaches a decoder.** No
//! call constructs a trace writer - there is no writer dependency to
//! construct one from - and the preload's sender takes distillates and
//! never events:
//!
//! ```compile_fail,E0308
//! // The sender takes the projection's own type, never a raw event.
//! let event = weaver_analysis::Event::parse("{}").unwrap();
//! let rule = weaver_analysis::selection::Election::diagnostic();
//! let mut sender = weaver_analysis::preload::open_with(Vec::new(), "s-1", &rule).unwrap();
//! sender.send(&event);
//! ```
//!
//! **One preload per standing of this driver**, per `weaver-analysis-Spec`
//! section 4, whose instrument is a compile-fail pin on the shape that
//! would break it. **Both of this crate's pins are written here**, each
//! reaching the crate the way a caller reaches it, through the public
//! path rather than through a module's internals, and a citation sits
//! with its own doctest, so both citations sit here too. That is where
//! these two are written and not where a compile-fail pin has to be
//! written: rustdoc collects a doctest from any documented item, and a
//! module holding a pin of its own cites it from its own header. The
//! structure each rests on is its own module's, the seal consuming the
//! sender being `preload.rs`'s.
//!
//! ```compile_fail,E0382
//! // One preload per standing: the seal consumes the sender.
//! let rule = weaver_analysis::selection::Election::diagnostic();
//! let mut sender = weaver_analysis::preload::open_with(Vec::new(), "s-1", &rule).unwrap();
//! sender.seal().unwrap();
//! sender.send(todo!());
//! ```

pub mod acts;
pub mod bar;
pub mod branch;
pub mod calls;
pub mod capture;
pub mod cells;
pub mod changes;
pub mod chat;
pub mod clear;
pub mod declare;
pub mod deposit;
pub mod dropped;
pub mod exact;
pub mod failures;
pub mod feed;
pub mod field;
pub mod header;
pub mod herobench;
pub mod input;
pub mod inventory;
pub mod lens;
pub mod lineage;
pub mod lost;
pub mod marks;
pub mod over;
pub mod page;
pub mod preload;
pub mod project;
pub mod ran;
pub mod reading;
pub mod record;
pub mod refusal;
pub mod replay;
pub mod result;
pub mod runs;
pub mod selection;
pub mod shown;
pub mod signals;
pub mod source;
pub mod stages;
pub mod stream;
pub mod transcript;
pub mod turns;
pub mod unsure;

pub use capture::{Capture, Comparison, Provenance, compare};
pub use declare::{AnalystInputs, DeriveRefusal, derive};
pub use field::{Address, Answer, FieldReader};
pub use lens::{
    Lens, LensRefusal, Manifest, Unembedding, WeightsDigest, manifest_path_for, read_manifest,
    rms_epsilon, sha256_hex_of_file, shards_for, verify_weights,
};
pub use project::{CutRefusal, Distillate, ELECTION, cut_run, cut_through};
pub use reading::{Bracket, Gated, Outcome};
pub use record::{Envelope, Event, parse_record, value_at};
pub use runs::{Divergence, RunComparison, compare_runs};
pub use signals::{Point, Series, Signals};
pub use stream::{Drained, Reader, Step};
pub use turns::TurnKind;
