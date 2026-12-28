use crate::road::interchange::Design;

pub(super) fn description(design: Design) -> &'static str {
    match design {
        Design::Diamond => {
            "A raised highway with four ramps. Click a straight road or an overpass, or drag to rotate on open land."
        }
        Design::Overpass => {
            "A raised highway crosses another road without a turn. Click a road or drag to rotate on open land."
        }
        Design::Ramps => {
            "Two ramps serve one side of a highway. Drag from the highway toward the side you want."
        }
    }
}
