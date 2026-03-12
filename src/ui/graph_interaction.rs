/// Which element is being dragged in the editable curve graph.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DragTarget {
    ControlPoint(usize),
    HandleIn(usize),
    HandleOut(usize),
}

/// State for graph mouse interactions.
#[derive(Debug, Default)]
pub struct GraphInteraction {
    pub drag_target: Option<DragTarget>,
    pub hovered_point: Option<usize>,
}
