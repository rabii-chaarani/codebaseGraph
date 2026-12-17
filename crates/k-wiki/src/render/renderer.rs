use super::*;
impl Renderer {
    pub fn new(options: RenderOptions) -> Result<Self, RenderError> {
        let routes = RouteHelper::new(&options.base_path)?;
        Ok(Self { options, routes })
    }

    pub fn routes(&self) -> &RouteHelper {
        &self.routes
    }
}
