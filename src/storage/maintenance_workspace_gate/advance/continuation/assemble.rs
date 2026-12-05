use super::super::super::prepared::PreparedWorkspaceRemoval;
use super::super::admission::Admission;
use super::super::effects::Effects;
use super::super::subject::Subject;
use super::attempt::Attempt;

pub(super) fn view<'a>(
    prepared: &'a mut PreparedWorkspaceRemoval,
    admission: &'a mut Admission,
    effect_entries: usize,
    done_entries: usize,
) -> Attempt<'a> {
    let subject = Subject {
        spec: &prepared.spec,
        present: prepared.present_now,
        parent: &admission.parent,
        root: admission.root.as_ref(),
    };
    let effects = Effects {
        usable: &mut prepared.usable,
        transport: &mut prepared.transport,
        controls: &admission.controls,
        guards: &mut admission.guards,
        effect_entries,
        done_entries,
    };

    Attempt {
        epoch: &mut prepared.epoch,
        observed: &prepared.observed,
        visit: &mut prepared.visit,
        subject,
        effects,
    }
}
