pub(super) fn directory_path_from_route(route_id: &str) -> Option<&str> {
    route_id
        .split_once(":directory:")
        .map(|(_, path)| if path == "/" { "" } else { path })
}
