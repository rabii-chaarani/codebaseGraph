use super::*;
pub(super) fn build(
    handles: &mut [HANDLE; 3],
    jobs: &mut [HANDLE; 1],
) -> Result<Attributes, String> {
    let mut attributes = Attributes::new()?;
    attributes.set(
        PROC_THREAD_ATTRIBUTE_HANDLE_LIST,
        handles.as_mut_ptr().cast(),
        size_of_val(handles),
    )?;
    attributes.set(
        PROC_THREAD_ATTRIBUTE_JOB_LIST,
        jobs.as_mut_ptr().cast(),
        size_of_val(jobs),
    )?;
    Ok(attributes)
}
