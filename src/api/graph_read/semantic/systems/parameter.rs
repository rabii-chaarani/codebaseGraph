use super::*;
impl File<'_> {
    // C prototypes inside types have private parameter lists. Go named
    // results and ordinary arguments belong directly to the free function.
    pub(super) fn signature_parameter(&self, i: usize, scope: usize) -> bool {
        let Some(list) = self.nodes[i].parent else {
            return false;
        };
        if self.function(scope) != Some(scope) {
            return false;
        }
        let owner = if self.c_family() {
            self.field_child(scope, "declarator")
        } else {
            Some(scope)
        };
        self.nodes[list].kind == "parameter_list"
            && self.nodes[list].parent == owner
            && matches!(self.nodes[list].field, Some("parameters" | "result"))
    }
}
