//! conforms: analysis-an-output-names-what-it-ran-on
//!
//! What each output of a turn ran on, per `weaver-analysis-Spec` section 13:
//! the model, the adapter and the temperature, as the record of its own
//! generation names them. A loop may choose the last two for each decode, so
//! a turn may hold several and none of them is said of the turn as a whole.

use serde::Serialize;
use serde_json::value::RawValue;

use crate::record::value_at;

/// One setting, with the outputs that it gave.
#[derive(Debug, Clone, Serialize)]
pub struct Ran {
    /// The model's file, less its folders, which are the appliance's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// **`null` where the record says that none was loaded**, and absent where
    /// it says nothing of one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adapter: Option<Option<Adapter>>,
    /// As the record spelled it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<Box<RawValue>>,
    /// The sequences of its `model.output` steps, in order.
    pub outputs: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Adapter {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scale: Option<Box<RawValue>>,
}

/// The settings of a turn as its lines are read: a generation's request, its
/// output and then its measurement.
#[derive(Debug, Clone, Default)]
pub(crate) struct Reading {
    /// One for each output, in order.
    each: Vec<Ran>,
    /// What the request before the next output names.
    asked: Option<Ran>,
    /// The last output has not met its measurement.
    owed: bool,
}

impl Reading {
    pub fn read(&mut self, kind: &str, sequence: &str, payload: Option<&RawValue>) {
        let member = |path| payload.and_then(|payload| value_at(payload, path));
        match kind {
            "model.request" => {
                self.owed = false;
                self.asked = Some(Ran {
                    model: None,
                    adapter: member("adapter").and_then(adapter),
                    temperature: member("sampling.temperature")
                        .filter(|t| t.get() != "null")
                        .map(ToOwned::to_owned),
                    outputs: Vec::new(),
                });
            }
            "model.output" => {
                let mut ran = self.asked.take().unwrap_or(Ran {
                    model: None,
                    adapter: None,
                    temperature: None,
                    outputs: Vec::new(),
                });
                ran.outputs.push(sequence.to_owned());
                self.each.push(ran);
                self.owed = true;
            }
            "model.measurement" => {
                if let Some(ran) = self.each.last_mut().filter(|_| self.owed) {
                    ran.model = member("model").and_then(name);
                    ran.adapter = ran.adapter.take().or(member("adapter").and_then(adapter));
                }
                self.owed = false;
                self.asked = None;
            }
            _ => {}
        }
    }

    /// Lines are lost here, or the run was loaded anew, so what stands before is
    /// of no output after it.
    pub fn broken(&mut self) {
        self.asked = None;
        self.owed = false;
    }

    /// Each different setting once, in the order used.
    pub fn told(&self) -> Vec<Ran> {
        let mut told: Vec<Ran> = Vec::new();
        for ran in &self.each {
            match told.iter_mut().find(|one| one.names() == ran.names()) {
                Some(one) => one.outputs.extend(ran.outputs.iter().cloned()),
                None => told.push(ran.clone()),
            }
        }
        told
    }
}

impl Ran {
    fn names(&self) -> impl PartialEq {
        let adapter = self.adapter.as_ref().map(|adapter| {
            let named = adapter.as_ref();
            named.map(|a| (a.name.clone(), a.scale.as_ref().map(|s| s.get().to_owned())))
        });
        let temperature = self.temperature.as_ref().map(|t| t.get().to_owned());
        (self.model.clone(), adapter, temperature)
    }
}

/// A file's own name.
fn name(file: &RawValue) -> Option<String> {
    let file: String = serde_json::from_str(file.get()).ok()?;
    let name = file.trim_end_matches('/').rsplit('/').next()?;
    (!name.is_empty()).then(|| name.to_owned())
}

/// What `adapter` says, or nothing where it is of no form known here.
fn adapter(value: &RawValue) -> Option<Option<Adapter>> {
    match value.get().as_bytes().first()? {
        b'n' => Some(None),
        b'{' => Some(Some(Adapter {
            name: value_at(value, "artifact").and_then(name),
            scale: value_at(value, "scale")
                .filter(|scale| scale.get() != "null")
                .map(ToOwned::to_owned),
        })),
        _ => None,
    }
}
