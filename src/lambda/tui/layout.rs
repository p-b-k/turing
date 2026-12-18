////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// Layout logic
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(Clone, Debug, PartialEq)]
pub enum Direction {
    North, South, East, West
}

#[derive(Clone, Debug, PartialEq)]
pub enum WPath {
    End,
    Split(Direction, Box<WPath>)
}

#[derive(Clone, Debug, PartialEq)]
pub enum Page {
    Help,
    Logs,
    Hist,
    Term
}

#[derive(Clone, Debug, PartialEq)]
pub enum InputMode {
    Main,
    Term(String, String, usize),
    Menu(usize),
    Cmd,
    Query,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Layout {
    Split(Direction, usize, Box<Layout>, Box<Layout>),
    // TODO Change MenuItem to something else, like Window or something
    Window(Page)
}


