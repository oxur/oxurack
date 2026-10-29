use oxurack_mod_turingmachine::{Scale, StepOutputs};
fn serialization_contract<T: serde::Serialize + for<'de> serde::Deserialize<'de>>() {}
fn main() { serialization_contract::<Scale>(); serialization_contract::<StepOutputs>(); }
