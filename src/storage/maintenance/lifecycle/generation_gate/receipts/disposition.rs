mod budget;
mod legacy;
mod observe;
mod published;

pub(crate) use observe::observe_generation_disposition;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GenerationDisposition {
    Untracked,
    Published,
    Final,
    Unknown,
}
