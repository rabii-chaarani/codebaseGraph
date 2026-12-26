use super::*;
pub(super) fn run_guardian(path: &Path) -> Result<(), String> {
    let launch = lease::read(path)?;
    // The child opens its OWN shared gate before acquiring lifecycle ownership.
    // Inherited descriptors are not portable evidence of parent liveness.
    let startup = launch
        .workspace_startup
        .as_ref()
        .map(|binding| binding.acquire())
        .transpose()
        .map_err(err)?;
    let mut d = launch.descriptor;
    let lease = lease::acquire(&d.lifecycle_dir)?;
    if let Some(startup) = &startup {
        startup.recheck_building().map_err(err)?;
    }

    lease::check(&d.lifecycle_dir, path)?;
    let owner_gone = owner::monitor();
    let listener = listener::bind(&mut d)?;
    let mut child = platform::Contained::spawn(&launch.spec, &mut d)?;
    d.worker_pid = child.id();

    let mut state = Supervision::announce(&d, &owner_gone);
    drop(startup);
    state.run(&listener, &owner_gone, &mut child, &d, &launch.spec);
    report::finish(&d, &mut child, state)?;
    drop(lease);
    Ok(())
}
