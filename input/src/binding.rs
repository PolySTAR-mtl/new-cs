use super::{action::Action, trigger::Trigger, trigger_data_output::TriggerDataOutput};

pub struct Binding {
    pub trigger: Trigger,
    pub trigger_data_output: TriggerDataOutput,
    pub action: Action,
}
