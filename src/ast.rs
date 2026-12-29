#[derive(Debug, Clone)]
pub enum Expr {
    Number(f64),
    Str(String),
    Bool(bool),
    Var(String),
    Input(Option<Box<Expr>>),
    List(Vec<Expr>),
    Index {
        list: Box<Expr>,
        index: Box<Expr>,
    },
    Call {
        name: String,
        args: Vec<Expr>,
    },
    Binary {
        left: Box<Expr>,
        op: BinOp,
        right: Box<Expr>,
    },
    Unary {
        op: UnOp,
        expr: Box<Expr>,
    },
}

#[derive(Debug, Clone, Copy)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Eq,
    Ne,
    Lt,
    Gt,
    Le,
    Ge,
}

#[derive(Debug, Clone, Copy)]
pub enum UnOp {
    Neg,
    Not,
}

#[derive(Debug, Clone)]
pub enum Stmt {
    Let { name: String, value: Expr },
    Print(Expr),
    If {
        cond: Expr,
        then_branch: Vec<Stmt>,
        else_branch: Option<Vec<Stmt>>,
    },
    While {
        cond: Expr,
        body: Vec<Stmt>,
    },
    For {
        var: String,
        iter: Expr,
        body: Vec<Stmt>,
    },
    Func {
        name: String,
        params: Vec<String>,
        body: Vec<Stmt>,
    },
    Play {
        sound: Expr,
    },
    Particles {
        count: Expr,
        x: Expr,
        y: Expr,
        effect: Option<Expr>,
    },
    Save {
        path: Expr,
    },
    Load {
        path: Expr,
    },
    World3D {
        width: Expr,
        height: Expr,
        body: Vec<Stmt>,
    },
    Cube3D {
        x: Expr,
        y: Expr,
        z: Expr,
        size: Expr,
        r: Expr,
        g: Expr,
        b: Expr,
    },
    Sphere3D {
        x: Expr,
        y: Expr,
        z: Expr,
        radius: Expr,
        r: Expr,
        g: Expr,
        b: Expr,
    },
    Ground3D,
    Place3D {
        x: Expr,
        y: Expr,
        z: Expr,
    },
    Break3D {
        x: Expr,
        y: Expr,
        z: Expr,
    },
    Player3D {
        x: Expr,
        y: Expr,
        z: Expr,
    },
    Move3D {
        speed: Expr,
    },
    Jump3D {
        strength: Expr,
    },
    Website {
        title: Expr,
        body: Vec<Stmt>,
    },
    Page {
        name: Expr,
        body: Vec<Stmt>,
    },
    Text {
        content: Expr,
    },
    Model3D {
        name: Expr,
        color: Option<Expr>,
    },
    Button {
        label: Expr,
        url: Option<Expr>,
    },
    Image {
        src: Expr,
        alt: Option<Expr>,
    },
    Link {
        label: Expr,
        url: Expr,
    },
    Shop {
        body: Vec<Stmt>,
    },
    Product {
        name: Expr,
        price: Expr,
    },
    Cart,
    Buy {
        label: Option<Expr>,
    },
    Blog {
        body: Vec<Stmt>,
    },
    Post {
        title: Expr,
        content: Expr,
    },
    Portfolio {
        body: Vec<Stmt>,
    },
    Gallery {
        body: Vec<Stmt>,
    },
    Color {
        value: Expr,
    },
    Background {
        value: Expr,
    },
    Font {
        value: Expr,
    },
    Style {
        body: Vec<Stmt>,
    },
    Serve {
        port: Expr,
    },
    MobileApp {
        body: Vec<Stmt>,
    },
    DesktopApp {
        body: Vec<Stmt>,
    },
    SaveData {
        key: Expr,
        value: Expr,
    },
    LoadData {
        key: Expr,
    },
    Table {
        name: Expr,
    },
    HostNet {
        port: Expr,
    },
    JoinNet {
        ip: Expr,
        port: Expr,
    },
    SendNet {
        message: Expr,
    },
    Gamepad {
    },
    Video {
        path: Expr,
    },
    Camera {
    },
    AiChat {
        prompt: Expr,
    },
    AiGenerate {
        topic: Expr,
    },
    AiHelp {
        code: Expr,
    },
    AlertWeb {
        message: Expr,
    },
    ToggleWeb {
        target: Expr,
    },
    OnClickWeb {
        target: Expr,
        code: Expr,
    },
    OnHoverWeb {
        target: Expr,
        color: Expr,
    },
    FieldWeb {
        placeholder: Expr,
        target: Option<Expr>,
    },
    Window {
        width: Expr,
        height: Expr,
        title: Option<Expr>,
        body: Vec<Stmt>,
    },
    Clear {
        r: Expr,
        g: Expr,
        b: Expr,
    },
    Rect {
        x: Expr,
        y: Expr,
        w: Expr,
        h: Expr,
        r: Expr,
        g: Expr,
        b: Expr,
    },
    Circle {
        x: Expr,
        y: Expr,
        radius: Expr,
        r: Expr,
        g: Expr,
        b: Expr,
    },
    Line {
        x1: Expr,
        y1: Expr,
        x2: Expr,
        y2: Expr,
        r: Expr,
        g: Expr,
        b: Expr,
    },
    Pixel {
        x: Expr,
        y: Expr,
        r: Expr,
        g: Expr,
        b: Expr,
    },
    Expr(Expr),
}
