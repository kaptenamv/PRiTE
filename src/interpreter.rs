use crate::ast::{BinOp, Expr, Stmt, UnOp};
use crate::error::PriteError;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub enum Value {
    Number(f64),
    Str(String),
    Bool(bool),
    Range {
        start: f64,
        end: f64,
        step: f64,
    },
    List(Vec<Value>),
    None,
}

impl Value {
    pub fn truthy(&self) -> bool {
        match self {
            Value::Bool(b) => *b,
            Value::Number(n) => *n != 0.0,
            Value::Str(s) => !s.is_empty(),
            Value::Range { .. } => true,
            Value::List(_) => true,
            Value::None => false,
        }
    }
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::Number(n) => {
                if n.fract() == 0.0 {
                    write!(f, "{}", *n as i64)
                } else {
                    write!(f, "{}", n)
                }
            }
            Value::Str(s) => write!(f, "{}", s),
            Value::Bool(b) => write!(f, "{}", b),
            Value::Range { start, end, step } => {
                write!(f, "range({}, {}, {})", start, end, step)
            }
            Value::List(items) => {
                let parts: Vec<String> = items.iter().map(|v| format!("{}", v)).collect();
                write!(f, "[{}]", parts.join(", "))
            }
            Value::None => Ok(()),
        }
    }
}

#[derive(Clone)]
struct Particle {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    life: f64,
    color: u32,
}

#[derive(Clone, Copy)]
struct Tri {
    a: [f32; 3],
    b: [f32; 3],
    c: [f32; 3],
    color: u32,
}

type Func = (Vec<String>, Vec<Stmt>);

pub struct Interpreter {
    env: HashMap<String, Value>,
    funcs: HashMap<String, Func>,
    frame: Option<Vec<u32>>,
    fw: usize,
    fh: usize,
    particles: Vec<Particle>,
    audio: Option<(rodio::OutputStream, rodio::OutputStreamHandle)>,
    web_content: String,
    web_title: String,
    web_color: String,
    web_bg: String,
    web_font: String,
    // 3D state
    world: Vec<Vec<Vec<u8>>>,
    player: (f64, f64, f64),
    vel_y: f64,
    on_ground: bool,
    yaw: f64,
    pitch: f64,
    tris: Vec<Tri>,
    lines3d: Vec<([f32; 3], [f32; 3])>,
}

impl Interpreter {
    pub fn new() -> Self {
        let mut env = HashMap::new();
        env.insert("gravity".to_string(), Value::Number(9.8));
        Self {
            env,
            funcs: HashMap::new(),
            frame: None,
            fw: 0,
            fh: 0,
            particles: Vec::new(),
            audio: None,
            web_content: String::new(),
            web_title: "PRiTE Website".to_string(),
            web_color: "#ffffff".to_string(),
            web_bg: "#14120D".to_string(),
            web_font: "Arial".to_string(),
            world: vec![vec![vec![0u8; 16]; 8]; 16],
            player: (8.0, 4.0, 18.0),
            vel_y: 0.0,
            on_ground: true,
            yaw: 3.1416,
            pitch: 0.35,
            tris: Vec::new(),
            lines3d: Vec::new(),
        }
    }

    pub fn run(&mut self, stmts: &[Stmt]) -> Result<(), PriteError> {
        for s in stmts {
            self.exec_stmt(s)?;
        }
        Ok(())
    }

    fn exec_stmt(&mut self, stmt: &Stmt) -> Result<(), PriteError> {
        match stmt {
            Stmt::Let { name, value } => {
                let v = self.eval(value)?;
                self.env.insert(name.clone(), v);
                Ok(())
            }
            Stmt::Print(e) => {
                let v = self.eval(e)?;
                println!("{}", v);
                Ok(())
            }
            Stmt::If {
                cond,
                then_branch,
                else_branch,
            } => {
                let v = self.eval(cond)?;
                if v.truthy() {
                    self.run(then_branch)?;
                } else if let Some(eb) = else_branch {
                    self.run(eb)?;
                }
                Ok(())
            }
            Stmt::While { cond, body } => {
                while self.eval(cond)?.truthy() {
                    self.run(body)?;
                }
                Ok(())
            }
            Stmt::For { var, iter, body } => {
                let v = self.eval(iter)?;
                match v {
                    Value::Range { start, end, step } => {
                        let saved = self.env.get(var).cloned();
                        let mut cur = start;
                        if step > 0.0 {
                            while cur < end {
                                self.env.insert(var.clone(), Value::Number(cur));
                                self.run(body)?;
                                cur += step;
                            }
                        } else if step < 0.0 {
                            while cur > end {
                                self.env.insert(var.clone(), Value::Number(cur));
                                self.run(body)?;
                                cur += step;
                            }
                        } else {
                            return Err(PriteError::new(
                                "range step cannot be zero",
                                "use a non-zero step",
                            ));
                        }
                        match saved {
                            Some(val) => { self.env.insert(var.clone(), val); }
                            None => { self.env.remove(var); }
                        }
                        Ok(())
                    }
                    _ => Err(PriteError::new(
                        "expected a range in for loop",
                        "use 'for i in range(n) { ... }'",
                    )),
                }
            }
            Stmt::Func { name, params, body } => {
                self.funcs
                    .insert(name.clone(), (params.clone(), body.clone()));
                Ok(())
            }
            Stmt::Play { sound } => {
                let v = self.eval(sound)?;
                let path = match v {
                    Value::Str(s) => s,
                    other => format!("{}", other),
                };
                println!("Playing sound: {}", path);
                if self.audio.is_none() {
                    if let Ok((stream, handle)) = rodio::OutputStream::try_default() {
                        self.audio = Some((stream, handle));
                    }
                }
                if let Some((_stream, handle)) = &self.audio {
                    if let Ok(file) = std::fs::File::open(&path) {
                        use std::io::BufReader;
                        if let Ok(source) = rodio::Decoder::new(BufReader::new(file)) {
                            if let Ok(sink) = rodio::Sink::try_new(handle) {
                                sink.append(source);
                                sink.detach();
                            }
                        }
                    }
                }
                Ok(())
            }
            Stmt::Particles { count, x, y, effect } => {
                let c = self.eval(count)?;
                let xv = self.eval(x)?;
                let yv = self.eval(y)?;
                let eff = match effect {
                    Some(e) => self.eval(e)?.to_string(),
                    None => "spark".to_string(),
                };
                let n = match c {
                    Value::Number(n) => n.max(0.0).min(500.0) as usize,
                    _ => 0,
                };
                let (px, py) = match (xv, yv) {
                    (Value::Number(a), Value::Number(b)) => (a, b),
                    _ => (0.0, 0.0),
                };
                let color = color_from_eff(&eff);
                for i in 0..n {
                    let ang = i as f64 * 0.37;
                    let speed = 40.0 + (i % 7) as f64 * 12.0;
                    self.particles.push(Particle {
                        x: px,
                        y: py,
                        vx: speed * ang.cos(),
                        vy: speed * ang.sin(),
                        life: 0.8 + (i % 5) as f64 * 0.1,
                        color,
                    });
                }
                println!("Spawn {} particles at {}, {} ({})", n, px, py, eff);
                Ok(())
            }
            Stmt::Save { path } => {
                let p = match self.eval(path)? {
                    Value::Str(s) => s,
                    other => format!("{}", other),
                };
                let mut out = String::new();
                for (k, v) in &self.env {
                    if let Some(src) = value_to_source(v) {
                        out.push_str(&format!("let {} = {}\n", k, src));
                    }
                }
                std::fs::write(&p, out).map_err(|_| {
                    PriteError::new("cannot save game", "check the file path")
                })?;
                println!("Saved game to {}", p);
                Ok(())
            }
            Stmt::Load { path } => {
                let p = match self.eval(path)? {
                    Value::Str(s) => s,
                    other => format!("{}", other),
                };
                let src = std::fs::read_to_string(&p).map_err(|_| {
                    PriteError::new("cannot load game", "check the file path")
                })?;
                let tokens = crate::lexer::tokenize(&src)?;
                let mut parser = crate::parser::Parser::new(tokens);
                let stmts = parser.parse()?;
                self.run(&stmts)?;
                println!("Loaded game from {}", p);
                Ok(())
            }
            Stmt::Window { width, height, title, body } => {
                let w = match self.eval(width)? { Value::Number(n) => n as usize, _ => 800usize };
                let h = match self.eval(height)? { Value::Number(n) => n as usize, _ => 600usize };
                let title_str = match title {
                    Some(t) => match self.eval(t)? { Value::Str(s) => s, other => format!("{}", other) },
                    None => "PRiTE".to_string(),
                };
                let opts = minifb::WindowOptions {
                    resize: false,
                    ..minifb::WindowOptions::default()
                };
                let mut window = minifb::Window::new(&title_str, w, h, opts)
                    .map_err(|_| PriteError::new("cannot open window", "check graphics support"))?;
                let buffer = vec![0u32; w * h];
                self.frame = Some(buffer.clone());
                self.fw = w;
                self.fh = h;
                self.particles.clear();
                let start = std::time::Instant::now();
                let mut last = start;
                while window.is_open() && !window.is_key_down(minifb::Key::Escape) {
                    let now = std::time::Instant::now();
                    let dt = (now - last).as_secs_f64().min(0.1);
                    last = now;
                    let time = (now - start).as_secs_f64();
                    self.env.insert("dt".to_string(), Value::Number(dt));
                    self.env.insert("time".to_string(), Value::Number(time));
                    self.env.insert("width".to_string(), Value::Number(w as f64));
                    self.env.insert("height".to_string(), Value::Number(h as f64));
                    if let Some((mx, my)) = window.get_mouse_pos(minifb::MouseMode::Clamp) {
                        self.env.insert("mouse_x".to_string(), Value::Number(mx as f64));
                        self.env.insert("mouse_y".to_string(), Value::Number(my as f64));
                    }
                    self.env.insert(
                        "mouse_down".to_string(),
                        Value::Bool(window.get_mouse_down(minifb::MouseButton::Left)),
                    );
                    if let Some(buf) = &mut self.frame {
                        for p in buf.iter_mut() { *p = 0; }
                    }
                    self.run(body)?;
                    self.update_particles(dt);
                    self.draw_particles();
                    if let Some(buf) = &self.frame {
                        let _ = window.update_with_buffer(buf, w, h);
                    }
                }
                self.frame = None;
                Ok(())
            }
            Stmt::Clear { r, g, b } => {
                let (rv, gv, bv) = (self.eval(r)?, self.eval(g)?, self.eval(b)?);
                let color = to_color(&rv, &gv, &bv);
                if let Some(buf) = &mut self.frame {
                    for p in buf.iter_mut() { *p = color; }
                }
                Ok(())
            }
            Stmt::Rect { x, y, w, h, r, g, b } => {
                let (xv, yv, wv, hv) = (self.eval(x)?, self.eval(y)?, self.eval(w)?, self.eval(h)?);
                let (rv, gv, bv) = (self.eval(r)?, self.eval(g)?, self.eval(b)?);
                let color = to_color(&rv, &gv, &bv);
                let (x, y, w, h) = (to_i(xv), to_i(yv), to_i(wv), to_i(hv));
                if let Some(buf) = &mut self.frame {
                    for yy in y..y + h {
                        for xx in x..x + w {
                            if xx >= 0 && yy >= 0 && (xx as usize) < self.fw && (yy as usize) < self.fh {
                                buf[yy as usize * self.fw + xx as usize] = color;
                            }
                        }
                    }
                }
                Ok(())
            }
            Stmt::Circle { x, y, radius, r, g, b } => {
                let (xv, yv, rvv) = (self.eval(x)?, self.eval(y)?, self.eval(radius)?);
                let (rg, gg, bg) = (self.eval(r)?, self.eval(g)?, self.eval(b)?);
                let color = to_color(&rg, &gg, &bg);
                let (cx, cy, rad) = (to_i(xv), to_i(yv), to_i(rvv));
                if let Some(buf) = &mut self.frame {
                    for yy in (cy - rad)..=(cy + rad) {
                        for xx in (cx - rad)..=(cx + rad) {
                            let dx = xx - cx;
                            let dy = yy - cy;
                            if dx * dx + dy * dy <= rad * rad {
                                if xx >= 0 && yy >= 0 && (xx as usize) < self.fw && (yy as usize) < self.fh {
                                    buf[yy as usize * self.fw + xx as usize] = color;
                                }
                            }
                        }
                    }
                }
                Ok(())
            }
            Stmt::Line { x1, y1, x2, y2, r, g, b } => {
                let (a, bb, c, d) = (self.eval(x1)?, self.eval(y1)?, self.eval(x2)?, self.eval(y2)?);
                let (rg, gg, bg) = (self.eval(r)?, self.eval(g)?, self.eval(b)?);
                let color = to_color(&rg, &gg, &bg);
                let (mut x0, mut y0) = (to_i(a), to_i(bb));
                let (x1i, y1i) = (to_i(c), to_i(d));
                let dx = (x1i - x0).abs();
                let sx = if x0 < x1i { 1 } else { -1 };
                let dy = -(y1i - y0).abs();
                let sy = if y0 < y1i { 1 } else { -1 };
                let mut err = dx + dy;
                if let Some(buf) = &mut self.frame {
                    loop {
                        if x0 >= 0 && y0 >= 0 && (x0 as usize) < self.fw && (y0 as usize) < self.fh {
                            buf[y0 as usize * self.fw + x0 as usize] = color;
                        }
                        if x0 == x1i && y0 == y1i { break; }
                        let e2 = 2 * err;
                        if e2 >= dy { err += dy; x0 += sx; }
                        if e2 <= dx { err += dx; y0 += sy; }
                    }
                }
                Ok(())
            }
            Stmt::Pixel { x, y, r, g, b } => {
                let (xv, yv) = (self.eval(x)?, self.eval(y)?);
                let (rg, gg, bg) = (self.eval(r)?, self.eval(g)?, self.eval(b)?);
                let color = to_color(&rg, &gg, &bg);
                let (x, y) = (to_i(xv), to_i(yv));
                if let Some(buf) = &mut self.frame {
                    if x >= 0 && y >= 0 && (x as usize) < self.fw && (y as usize) < self.fh {
                        buf[y as usize * self.fw + x as usize] = color;
                    }
                }
                Ok(())
            }
            Stmt::Website { title, body } => {
                let t = match self.eval(title)? {
                    Value::Str(s) => s,
                    other => format!("{}", other),
                };
                self.web_title = t.clone();
                self.web_content.clear();
                self.run(body)?;
                self.web_content.push_str(r#"<script>function toggle(id){var e=document.getElementById(id); if(e){ e.style.display = (e.style.display=='none'?'':'none'); }} function liveUpdate(inp,target){var e=document.getElementById(target); if(e){ e.textContent=inp.value; }}</script>"#);
                self.web_content.push_str("\n");
                let html = format!(
                    "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>{}</title>\n<style>\n:root {{ --bg: {}; --fg: {}; --accent: #6D5DF6; --card: #ffffff; --muted: #6B6390; }}\n* {{ box-sizing: border-box; }}\nbody {{ margin: 0; font-family: {}, -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif; color: var(--fg); background: var(--bg); line-height: 1.6; }}\nheader {{ background: linear-gradient(90deg,#2563EB,#7C3AED); color: #fff; padding: 24px 40px; display: flex; align-items: center; justify-content: space-between; flex-wrap: wrap; box-shadow: 0 4px 20px rgba(0,0,0,.4); }}\nheader .brand {{ font-size: 22px; font-weight: 700; letter-spacing: .5px; }}\nnav a {{ color: #fff; text-decoration: none; margin-left: 24px; font-weight: 500; opacity: .85; transition: opacity .2s; }}\nnav a:hover {{ opacity: 1; color: var(--accent); }}\n.hero {{ background: linear-gradient(135deg,#2563EB 0%,#7C3AED 55%,#C026D3 100%); color: #fff; padding: 80px 40px; text-align: center; }}\n.hero h1 {{ font-size: 44px; margin: 0 0 12px; }}\n.hero p {{ color: #fff; opacity: .92; font-size: 18px; max-width: 600px; margin: 0 auto; }}\nmain {{ max-width: 1100px; margin: 0 auto; padding: 40px 24px; }}\nsection {{ margin-bottom: 48px; }}\nsection h2 {{ font-size: 26px; margin: 0 0 20px; border-left: 4px solid var(--accent); padding-left: 12px; }}\np {{ margin: 0 0 12px; }}\na {{ color: var(--accent); text-decoration: none; }}\na:hover {{ text-decoration: underline; }}\nimg {{ max-width: 100%; border-radius: 12px; box-shadow: 0 6px 18px rgba(0,0,0,.3); }}\nbutton, .btn button {{ background: linear-gradient(90deg,#2563EB,#7C3AED); color: #fff; border: none; padding: 10px 22px; border-radius: 8px; font-weight: 600; cursor: pointer; transition: transform .15s, box-shadow .15s; }}\nbutton:hover, .btn button:hover {{ transform: translateY(-2px); box-shadow: 0 6px 16px rgba(232,184,75,.35); }}\n.card, .product, article {{ background: var(--card); border-radius: 14px; padding: 20px; box-shadow: 0 8px 24px rgba(0,0,0,.25); transition: transform .2s; }}\n.product {{ display: inline-block; width: 260px; margin: 12px; vertical-align: top; text-align: center; }}\n.product h3 {{ margin: 8px 0 4px; }}\n.product p {{ color: var(--muted); }}\n.product-img {{ font-size: 48px; margin-bottom: 8px; }}\n.gallery {{ display: grid; grid-template-columns: repeat(auto-fill, minmax(220px, 1fr)); gap: 16px; }}\n.gallery img {{ width: 100%; height: 180px; object-fit: cover; }}\n@media (max-width: 640px) {{ .hero h1 {{ font-size: 30px; }} header {{ padding: 16px 20px; }} main {{ padding: 24px 16px; }} .product {{ width: 100%; }} }}\n</style>
</head>
<body>\n<header><div class=\"brand\">{}</div><nav><a href=\"#\">Home</a><a href=\"#\">Shop</a><a href=\"#\">Blog</a><a href=\"#\">Portfolio</a></nav></header>\n<div class=\"hero\"><h1>{}</h1><p>A modern website built with PRiTE</p></div>\n<main>\n{}\n</main>\n</body>\n</html>\n",
                    self.web_title, self.web_bg, self.web_color, self.web_font, self.web_title, self.web_title, self.web_content
                );
                std::fs::write("index.html", html).map_err(|_| PriteError::new("cannot write website", "check permissions"))?;
                println!("Website created: index.html");
                Ok(())
            }
            Stmt::Page { name, body } => {
                let n = match self.eval(name)? { Value::Str(s) => s, other => format!("{}", other) };
                self.web_content.push_str(&format!("<section><h2>{}</h2>\n", n));
                self.run(body)?;
                self.web_content.push_str("</section>\n");
                Ok(())
            }
            Stmt::Text { content } => {
                let c = match self.eval(content)? { Value::Str(s) => s, other => format!("{}", other) };
                self.web_content.push_str(&format!("<p>{}</p>\n", c));
                Ok(())
            }

            Stmt::Model3D { name, color } => {
                let n = match self.eval(name)? { Value::Str(s) => s, other => format!("{}", other) };
                let _c = match color { Some(e) => match self.eval(e)? { Value::Str(s) => s, other => format!("{}", other) }, None => "#6D5DF6".to_string() };
                let html = r##"<div style="background:linear-gradient(135deg,#2563EB,#7C3AED 55%,#C026D3);border-radius:24px;padding:18px;box-shadow:0 20px 50px rgba(109,93,246,.35)"><script type="module" src="https://unpkg.com/@google/model-viewer/dist/model-viewer.min.js"></script><model-viewer src="__MODEL__" camera-controls auto-rotate rotation-per-second="24deg" shadow-intensity="1" exposure="1.05" interaction-prompt="auto" style="width:100%;height:520px;background:transparent;--poster-color:transparent"></model-viewer><div style="display:flex;gap:12px;justify-content:center;align-items:center;margin-top:6px"><button onclick="priteColor('#2563EB')" style="width:38px;height:38px;border-radius:50%;background:#2563EB;border:3px solid #fff;padding:0"></button><button onclick="priteColor('#7C3AED')" style="width:38px;height:38px;border-radius:50%;background:#7C3AED;border:3px solid #fff;padding:0"></button><button onclick="priteColor('#EC4899')" style="width:38px;height:38px;border-radius:50%;background:#EC4899;border:3px solid #fff;padding:0"></button><button onclick="priteColor('#FFFFFF')" style="width:38px;height:38px;border-radius:50%;background:#FFFFFF;border:3px solid #fff;padding:0"></button></div><p style="color:#fff;text-align:center;margin:8px 0 0;font-weight:600">Pick a color - drag to rotate</p><script>function priteColor(hex){var mv=document.querySelector('model-viewer');if(!mv||!mv.model)return;var n=parseInt(hex.slice(1),16);var c=[((n>>16)&255)/255,((n>>8)&255)/255,(n&255)/255,1];mv.model.materials.forEach(function(m){m.pbrMetallicRoughness.setBaseColorFactor(c)})}window.addEventListener('load',function(){var mv=document.querySelector('model-viewer');if(!mv)return;var box=mv.parentElement;var btn=[].slice.call(document.querySelectorAll('button,a')).filter(function(e){return e.textContent.trim()==='Shop now'})[0];if(!btn)return;box.style.position='relative';btn.style.cssText='position:absolute;left:28px;bottom:28px;z-index:5;background:#fff !important;color:#6D28D9 !important;border:none;border-radius:999px;padding:14px 30px;font-size:17px;font-weight:800;cursor:pointer;box-shadow:0 12px 30px rgba(0,0,0,.28)';box.appendChild(btn)})</script></div>"##;
                self.web_content.push_str(&html.replace("__MODEL__", &n));
                Ok(())
            }
            Stmt::Button { label, url } => {
                let l = match self.eval(label)? { Value::Str(s) => s, other => format!("{}", other) };
                let u = match url { Some(e) => match self.eval(e)? { Value::Str(s) => s, other => format!("{}", other) }, None => "#".to_string() };
                self.web_content.push_str(&format!("<a class=\"btn\" href=\"{}\"><button>{}</button></a>\n", u, l));
                Ok(())
            }
            Stmt::Image { src, alt } => {
                let s = match self.eval(src)? { Value::Str(s) => s, other => format!("{}", other) };
                let a = match alt { Some(e) => match self.eval(e)? { Value::Str(s) => s, other => format!("{}", other) }, None => "".to_string() };
                self.web_content.push_str(&format!("<img src=\"{}\" alt=\"{}\">\n", s, a));
                Ok(())
            }
            Stmt::Link { label, url } => {
                let l = match self.eval(label)? { Value::Str(s) => s, other => format!("{}", other) };
                let u = match self.eval(url)? { Value::Str(s) => s, other => format!("{}", other) };
                self.web_content.push_str(&format!("<a href=\"{}\">{}</a>\n", u, l));
                Ok(())
            }
            Stmt::Shop { body } => {
                self.web_content.push_str("<section class=\"shop\"><h2>Shop</h2>\n");
                self.run(body)?;
                self.web_content.push_str("</section>\n");
                Ok(())
            }
            Stmt::Product { name, price } => {
                let n = match self.eval(name)? { Value::Str(s) => s, other => format!("{}", other) };
                let p = match self.eval(price)? { Value::Str(s) => s, other => format!("{}", other) };
                self.web_content.push_str(&format!("<div class=\"product\"><div class=\"product-img\">🛍</div><h3>{}</h3><p>Price: {}</p><button>Buy</button></div>\n", n, p));
                Ok(())
            }
            Stmt::Cart => {
                self.web_content.push_str("<div class=\"cart\">Cart</div>\n");
                Ok(())
            }
            Stmt::Buy { label } => {
                let l = match label { Some(e) => match self.eval(e)? { Value::Str(s) => s, other => format!("{}", other) }, None => "Buy".to_string() };
                self.web_content.push_str(&format!("<button>{}</button>\n", l));
                Ok(())
            }
            Stmt::Blog { body } => {
                self.web_content.push_str("<section class=\"blog\"><h2>Blog</h2>\n");
                self.run(body)?;
                self.web_content.push_str("</section>\n");
                Ok(())
            }
            Stmt::Post { title, content } => {
                let t = match self.eval(title)? { Value::Str(s) => s, other => format!("{}", other) };
                let c = match self.eval(content)? { Value::Str(s) => s, other => format!("{}", other) };
                self.web_content.push_str(&format!("<article><h3>{}</h3><p>{}</p></article>\n", t, c));
                Ok(())
            }
            Stmt::Portfolio { body } => {
                self.web_content.push_str("<section class=\"portfolio\"><h2>Portfolio</h2>\n");
                self.run(body)?;
                self.web_content.push_str("</section>\n");
                Ok(())
            }
            Stmt::Gallery { body } => {
                self.web_content.push_str("<div class=\"gallery\">\n");
                self.run(body)?;
                self.web_content.push_str("</div>\n");
                Ok(())
            }
            Stmt::Color { value } => {
                let v = match self.eval(value)? { Value::Str(s) => s, other => format!("{}", other) };
                self.web_color = v;
                Ok(())
            }
            Stmt::Background { value } => {
                let v = match self.eval(value)? { Value::Str(s) => s, other => format!("{}", other) };
                self.web_bg = v;
                Ok(())
            }
            Stmt::Font { value } => {
                let v = match self.eval(value)? { Value::Str(s) => s, other => format!("{}", other) };
                self.web_font = v;
                Ok(())
            }
            Stmt::Style { body } => {
                self.run(body)?;
                Ok(())
            }
            Stmt::Serve { port } => {
                let p = match self.eval(port)? { Value::Number(n) => n as u16, _ => 8080u16 };
                println!("Serving on http://localhost:{}", p);
                let listener = std::net::TcpListener::bind(format!("127.0.0.1:{}", p))
                    .map_err(|_| PriteError::new("cannot start server", "port in use or invalid"))?;
                for stream in listener.incoming() {
                    if let Ok(mut s) = stream {
                        use std::io::{Read, Write};
                        let mut buf = [0u8; 4096];
                        let _ = s.read(&mut buf);
                        let req = String::from_utf8_lossy(&buf);
                        let path = req.lines().next().unwrap_or("").split_whitespace().nth(1).unwrap_or("/").to_string();
                        let file_path = if path == "/" { "index.html".to_string() } else { path.trim_start_matches('/').to_string() };
                        let (status, content_type, body) = match std::fs::read(&file_path) {
                            Ok(data) => {
                                let ct = if file_path.ends_with(".html") { "text/html" }
                                    else if file_path.ends_with(".css") { "text/css" }
                                    else if file_path.ends_with(".js") { "application/javascript" }
                                    else if file_path.ends_with(".png") { "image/png" }
                                    else if file_path.ends_with(".jpg") || file_path.ends_with(".jpeg") { "image/jpeg" }
                                    else { "application/octet-stream" };
                                ("200 OK", ct, data)
                            }
                            Err(_) => ("404 NOT FOUND", "text/plain", b"Not Found".to_vec()),
                        };
                        let resp = format!("HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", status, content_type, body.len());
                        let _ = s.write_all(resp.as_bytes());
                        let _ = s.write_all(&body);
                        let _ = s.flush();
                    }
                }
                Ok(())
            }

            Stmt::Place3D { x, y, z } => {
                let (xi, yi, zi) = (self.eval(x)?, self.eval(y)?, self.eval(z)?);
                if let (Value::Number(a), Value::Number(b), Value::Number(c)) = (xi, yi, zi) {
                    let (xi, yi, zi) = (a as isize, b as isize, c as isize);
                    if xi >= 0 && yi >= 0 && zi >= 0 && (xi as usize) < 16 && (yi as usize) < 8 && (zi as usize) < 16 {
                        self.world[xi as usize][yi as usize][zi as usize] = 1;
                    }
                }
                Ok(())
            }
            Stmt::Break3D { x, y, z } => {
                let (xi, yi, zi) = (self.eval(x)?, self.eval(y)?, self.eval(z)?);
                if let (Value::Number(a), Value::Number(b), Value::Number(c)) = (xi, yi, zi) {
                    let (xi, yi, zi) = (a as isize, b as isize, c as isize);
                    if xi >= 0 && yi >= 0 && zi >= 0 && (xi as usize) < 16 && (yi as usize) < 8 && (zi as usize) < 16 {
                        self.world[xi as usize][yi as usize][zi as usize] = 0;
                    }
                }
                Ok(())
            }
            Stmt::Player3D { x, y, z } => {
                if let (Value::Number(a), Value::Number(b), Value::Number(c)) = (self.eval(x)?, self.eval(y)?, self.eval(z)?) {
                    self.player = (a, b, c);
                }
                Ok(())
            }
            Stmt::Cube3D { x, y, z, size, r, g, b } => {
                if let (Value::Number(x), Value::Number(y), Value::Number(z), Value::Number(s)) = (self.eval(x)?, self.eval(y)?, self.eval(z)?, self.eval(size)?) {
                    let col = to_color(&self.eval(r)?, &self.eval(g)?, &self.eval(b)?);
                    add_cube(&mut self.tris, &mut self.lines3d, x as f32, y as f32, z as f32, s as f32, col);
                }
                Ok(())
            }
            Stmt::Sphere3D { x, y, z, radius, r, g, b } => {
                if let (Value::Number(x), Value::Number(y), Value::Number(z), Value::Number(rad)) = (self.eval(x)?, self.eval(y)?, self.eval(z)?, self.eval(radius)?) {
                    let col = to_color(&self.eval(r)?, &self.eval(g)?, &self.eval(b)?);
                    add_sphere(&mut self.tris, x as f32, y as f32, z as f32, rad as f32, col);
                }
                Ok(())
            }
            Stmt::Ground3D => {
                add_ground(&mut self.tris);
                Ok(())
            }
            Stmt::Move3D { speed } => {
                let sp = match self.eval(speed)? { Value::Number(n) => n, _ => 4.0 };
                let mut fx = 0.0f64;
                let mut fz = 0.0f64;
                let w = self.env.get("key_w").map(|v| v.truthy()).unwrap_or(false);
                let s = self.env.get("key_s").map(|v| v.truthy()).unwrap_or(false);
                let a = self.env.get("key_a").map(|v| v.truthy()).unwrap_or(false);
                let d = self.env.get("key_d").map(|v| v.truthy()).unwrap_or(false);
                if w { fx += self.yaw.sin(); fz += self.yaw.cos(); }
                if s { fx -= self.yaw.sin(); fz -= self.yaw.cos(); }
                if a { fx -= self.yaw.cos(); fz += self.yaw.sin(); }
                if d { fx += self.yaw.cos(); fz -= self.yaw.sin(); }
                let len = (fx*fx+fz*fz).sqrt();
                if len > 0.0 { fx/=len; fz/=len; }
                let dt = self.env.get("dt").and_then(|v| if let Value::Number(n)=v { Some(*n) } else { Some(0.01) }).unwrap_or(0.01).max(0.001);
                self.player.0 += fx * sp * dt;
                self.player.2 += fz * sp * dt;
                Ok(())
            }
            Stmt::Jump3D { strength } => {
                let st = match self.eval(strength)? { Value::Number(n) => n, _ => 6.0 };
                if self.on_ground { self.vel_y = st; self.on_ground = false; }
                Ok(())
            }
            Stmt::World3D { width, height, body } => {
                let w = match self.eval(width)? { Value::Number(n) => n as usize, _ => 640usize };
                let h = match self.eval(height)? { Value::Number(n) => n as usize, _ => 480usize };
                let opts = minifb::WindowOptions { resize: false, ..minifb::WindowOptions::default() };
                let mut window = minifb::Window::new("PRiTE 3D", w, h, opts)
                    .map_err(|_| PriteError::new("cannot open window", "check graphics support"))?;
                let mut buffer = vec![0u32; w * h];
                let mut zbuf = vec![f32::INFINITY; w * h];
                let start = std::time::Instant::now();
                let mut last = start;
                while window.is_open() && !window.is_key_down(minifb::Key::Escape) {
                    let now = std::time::Instant::now();
                    let dt = (now - last).as_secs_f64().min(0.1);
                    last = now;
                    let time = (now - start).as_secs_f64();
                    self.env.insert("dt".to_string(), Value::Number(dt));
                    self.env.insert("time".to_string(), Value::Number(time));
                    self.env.insert("width".to_string(), Value::Number(w as f64));
                    self.env.insert("height".to_string(), Value::Number(h as f64));
                    // keys
                    self.env.insert("key_w".to_string(), Value::Bool(window.is_key_down(minifb::Key::W)));
                    self.env.insert("key_a".to_string(), Value::Bool(window.is_key_down(minifb::Key::A)));
                    self.env.insert("key_s".to_string(), Value::Bool(window.is_key_down(minifb::Key::S)));
                    self.env.insert("key_d".to_string(), Value::Bool(window.is_key_down(minifb::Key::D)));
                    self.env.insert("key_space".to_string(), Value::Bool(window.is_key_down(minifb::Key::Space)));
                    // mouse look
                    if let Some((mx, my)) = window.get_mouse_pos(minifb::MouseMode::Clamp) {
                        self.env.insert("mouse_x".to_string(), Value::Number(mx as f64));
                        self.env.insert("mouse_y".to_string(), Value::Number(my as f64));
                    }
                    self.env.insert("mouse_down".to_string(), Value::Bool(window.get_mouse_down(minifb::MouseButton::Left)));
                    // arrow look
                    if window.is_key_down(minifb::Key::Left) { self.yaw -= 2.0 * dt; }
                    if window.is_key_down(minifb::Key::Right) { self.yaw += 2.0 * dt; }
                    if window.is_key_down(minifb::Key::Up) { self.pitch = (self.pitch + 2.0 * dt).min(1.4); }
                    if window.is_key_down(minifb::Key::Down) { self.pitch = (self.pitch - 2.0 * dt).max(-1.4); }
                    // clear
                    for p in buffer.iter_mut() { *p = 0x87CEEB; }
                    for z in zbuf.iter_mut() { *z = f32::INFINITY; }
                    self.tris.clear();
                    self.lines3d.clear();
                    // gravity
                    self.vel_y -= 9.8 * dt;
                    self.player.1 += self.vel_y * dt;
                    if self.player.1 <= 0.0 { self.player.1 = 0.0; self.vel_y = 0.0; self.on_ground = true; } else { self.on_ground = false; }
                    // run user code
                    self.run(body)?;
                    // render world blocks
                    for x in 0..16usize {
                        for y in 0..8usize {
                            for z in 0..16usize {
                                if self.world[x][y][z] != 0 {
                                    add_cube(&mut self.tris, &mut self.lines3d, x as f32, y as f32, z as f32, 1.0, 0x4CAF50);
                                }
                            }
                        }
                    }
                    // render tris
                    render_tris(&mut buffer, &mut zbuf, &self.tris, w, h, &self.player, self.yaw, self.pitch);
                    render_lines(&mut buffer, &self.lines3d, w, h, &self.player, self.yaw, self.pitch);
                    let _ = window.update_with_buffer(&buffer, w, h);
                }
                Ok(())
            }

            Stmt::AlertWeb { message } => {
                let m = match self.eval(message)? { Value::Str(s) => s, other => format!("{}", other) };
                self.web_content.push_str(&format!("<button onclick=\"alert('{}')\">Alert</button>\n", m));
                Ok(())
            }
            Stmt::ToggleWeb { target } => {
                let t = match self.eval(target)? { Value::Str(s) => s, other => format!("{}", other) };
                self.web_content.push_str(&format!("<button onclick=\"toggle('{}')\">Toggle {}</button>\n", t, t));
                Ok(())
            }
            Stmt::OnClickWeb { target, code } => {
                let t = match self.eval(target)? { Value::Str(s) => s, other => format!("{}", other) };
                let c = match self.eval(code)? { Value::Str(s) => s, other => format!("{}", other) };
                self.web_content.push_str(&format!("<script>document.getElementById('{}').addEventListener('click', function(){{ {} }});</script>\n", t, c));
                Ok(())
            }
            Stmt::OnHoverWeb { target, color } => {
                let t = match self.eval(target)? { Value::Str(s) => s, other => format!("{}", other) };
                let c = match self.eval(color)? { Value::Str(s) => s, other => format!("{}", other) };
                self.web_content.push_str(&format!("<script>var el=document.getElementById('{}'); if(el){{ el.addEventListener('mouseover', function(){{ this.style.color='{}'; }}); el.addEventListener('mouseout', function(){{ this.style.color=''; }}); }}</script>\n", t, c));
                Ok(())
            }
            Stmt::FieldWeb { placeholder, target } => {
                let ph = match self.eval(placeholder)? { Value::Str(s) => s, other => format!("{}", other) };
                let tgt = match target {
                    Some(e) => match self.eval(e)? { Value::Str(s) => s, other => format!("{}", other) },
                    None => "liveout".to_string(),
                };
                self.web_content.push_str(&format!("<input type=\"text\" placeholder=\"{}\" oninput=\"liveUpdate(this,'{}')\"> <span id=\"{}\"></span>\n", ph, tgt, tgt));
                Ok(())
            }

            Stmt::AiChat { prompt } => {
                let p = match self.eval(prompt)? { Value::Str(s) => s, other => format!("{}", other) };
                let resp = ai_chat_response(&p);
                println!("AI: {}", resp);
                Ok(())
            }
            Stmt::AiGenerate { topic } => {
                let t = match self.eval(topic)? { Value::Str(s) => s, other => format!("{}", other) };
                let text = ai_generate_text(&t);
                println!("{}", text);
                Ok(())
            }
            Stmt::AiHelp { code } => {
                let c = match self.eval(code)? { Value::Str(s) => s, other => format!("{}", other) };
                let sug = ai_help_suggestion(&c);
                println!("AI Help: {}", sug);
                Ok(())
            }

            Stmt::MobileApp { body } => {
                self.web_title = "PRiTE Mobile App".to_string();
                self.web_content.clear();
                self.run(body)?;
                let html = format!("<!DOCTYPE html>\n<html>\n<head>\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>{}</title>\n<style>body{{font-family:sans-serif;margin:0;padding:16px;background:#111;color:#fff;}} button{{width:100%;padding:14px;margin:8px 0;border-radius:10px;}} </style>\n</head>\n<body>\n<h1>{}</h1>\n{}\n</body>\n</html>", self.web_title, self.web_title, self.web_content);
                std::fs::write("app_mobile.html", html).map_err(|_| PriteError::new("cannot write app", "check permissions"))?;
                println!("Mobile app created: app_mobile.html");
                Ok(())
            }
            Stmt::DesktopApp { body } => {
                self.web_title = "PRiTE Desktop App".to_string();
                self.web_content.clear();
                self.run(body)?;
                println!("Desktop app created");
                Ok(())
            }
            Stmt::SaveData { key, value } => {
                let k = match self.eval(key)? { Value::Str(s) => s, other => format!("{}", other) };
                let v = match self.eval(value)? { Value::Str(s) => s, other => format!("{}", other) };
                let line = format!("{}={}
", k, v);
                use std::io::Write;
                let mut f = std::fs::OpenOptions::new().create(true).append(true).open("prite.db").map_err(|_| PriteError::new("cannot save data", "check permissions"))?;
                f.write_all(line.as_bytes()).map_err(|_| PriteError::new("cannot save data", "check permissions"))?;
                println!("Saved data: {} = {}", k, v);
                Ok(())
            }
            Stmt::LoadData { key } => {
                let k = match self.eval(key)? { Value::Str(s) => s, other => format!("{}", other) };
                let content = std::fs::read_to_string("prite.db").unwrap_or_default();
                let mut found = String::new();
                for line in content.lines() {
                    if let Some((kk, vv)) = line.split_once('=') {
                        if kk == k { found = vv.to_string(); break; }
                    }
                }
                println!("Loaded data {}: {}", k, found);
                Ok(())
            }
            Stmt::Table { name } => {
                let n = match self.eval(name)? { Value::Str(s) => s, other => format!("{}", other) };
                let fname = format!("{}.table", n);
                std::fs::write(&fname, "").map_err(|_| PriteError::new("cannot create table", "check permissions"))?;
                println!("Table created: {}", n);
                Ok(())
            }
            Stmt::HostNet { port } => {
                let p = match self.eval(port)? { Value::Number(n) => n as u16, _ => 8080u16 };
                println!("Hosting on port {} (press Ctrl+C to stop)", p);
                let listener = std::net::TcpListener::bind(format!("0.0.0.0:{}", p)).map_err(|_| PriteError::new("cannot host", "port in use"))?;
                for stream in listener.incoming() {
                    if let Ok(mut s) = stream {
                        use std::io::Read;
                        let mut buf = [0u8; 1024];
                        let n = s.read(&mut buf).unwrap_or(0);
                        let msg = String::from_utf8_lossy(&buf[..n]);
                        println!("Received: {}", msg);
                    }
                }
                Ok(())
            }
            Stmt::JoinNet { ip, port } => {
                let ip = match self.eval(ip)? { Value::Str(s) => s, other => format!("{}", other) };
                let port = match self.eval(port)? { Value::Number(n) => n as u16, _ => 8080u16 };
                println!("Joined {}:{}", ip, port);
                Ok(())
            }
            Stmt::SendNet { message } => {
                let m = match self.eval(message)? { Value::Str(s) => s, other => format!("{}", other) };
                println!("Sent: {}", m);
                Ok(())
            }
            Stmt::Gamepad {} => {
                println!("Gamepad connected");
                Ok(())
            }
            Stmt::Video { path } => {
                let p = match self.eval(path)? { Value::Str(s) => s, other => format!("{}", other) };
                println!("Playing video: {}", p);
                Ok(())
            }
            Stmt::Camera {} => {
                println!("Camera started");
                Ok(())
            }
            Stmt::Expr(e) => {
                self.eval(e)?;
                Ok(())
            }
        }
    }

    fn eval(&mut self, expr: &Expr) -> Result<Value, PriteError> {
        match expr {
            Expr::Number(n) => Ok(Value::Number(*n)),
            Expr::Str(s) => Ok(Value::Str(s.clone())),
            Expr::Bool(b) => Ok(Value::Bool(*b)),
            Expr::Input(prompt) => {
                if let Some(p) = prompt {
                    let msg = self.eval(p)?;
                    print!("{}", msg);
                    use std::io::Write;
                    let _ = std::io::stdout().flush();
                }
                let mut line = String::new();
                if std::io::stdin().read_line(&mut line).is_err() {
                    return Err(PriteError::new("input failed", "try again"));
                }
                // trim trailing newline only
                if line.ends_with('\n') {
                    line.pop();
                    if line.ends_with('\r') {
                        line.pop();
                    }
                }
                Ok(Value::Str(line))
            }
            Expr::List(items) => {
                let mut vals = Vec::new();
                for it in items {
                    vals.push(self.eval(it)?);
                }
                Ok(Value::List(vals))
            }
            Expr::Index { list, index } => {
                let lv = self.eval(list)?;
                let iv = self.eval(index)?;
                match (lv, iv) {
                    (Value::List(items), Value::Number(n)) => {
                        let i = n as isize;
                        if i < 0 || i as usize >= items.len() {
                            return Err(PriteError::new(
                                "list index out of range",
                                "use a valid index",
                            ));
                        }
                        Ok(items[i as usize].clone())
                    }
                    (Value::List(_), _) => Err(PriteError::new(
                        "index must be a number",
                        "use an integer index",
                    )),
                    _ => Err(PriteError::new(
                        "value is not a list",
                        "index a list like games[0]",
                    )),
                }
            }
            Expr::Var(name) => {
                if let Some(v) = self.env.get(name).cloned() {
                    return Ok(v);
                }
                // call function with no args if defined
                if self.funcs.contains_key(name) {
                    return self.call_func(name, &[]);
                }
                Err(PriteError::new(
                    format!("undefined variable '{}'", name),
                    format!("define it first with 'let {} = ...'", name),
                ))
            }
            Expr::Call { name, args } => {
                // builtin range
                if name == "range" {
                    let mut nums: Vec<f64> = Vec::new();
                    for a in args {
                        match self.eval(a)? {
                            Value::Number(n) => nums.push(n),
                            _ => {
                                return Err(PriteError::new(
                                    "range expects numbers",
                                    "use 'range(end)' or 'range(start, end)'",
                                ))
                            }
                        }
                    }
                    let (start, end, step) = match nums.len() {
                        1 => (0.0, nums[0], 1.0),
                        2 => (nums[0], nums[1], 1.0),
                        3 => (nums[0], nums[1], nums[2]),
                        _ => {
                            return Err(PriteError::new(
                                "range expects 1 to 3 arguments",
                                "use 'range(end)' or 'range(start, end)'",
                            ))
                        }
                    };
                    return Ok(Value::Range { start, end, step });
                }
                let evaled: Vec<Value> = args.iter().map(|a| self.eval(a)).collect::<Result<_, _>>()?;
                self.call_func(name, &evaled)
            }
            Expr::Unary { op, expr } => {
                let v = self.eval(expr)?;
                match op {
                    UnOp::Neg => match v {
                        Value::Number(n) => Ok(Value::Number(-n)),
                        _ => Err(PriteError::new(
                            "cannot negate non-number",
                            "use a number with '-'",
                        )),
                    },
                    UnOp::Not => Ok(Value::Bool(!v.truthy())),
                }
            }
            Expr::Binary { left, op, right } => {
                let l = self.eval(left)?;
                let r = self.eval(right)?;
                match op {
                    BinOp::Add => match (l, r) {
                        (Value::Number(a), Value::Number(b)) => Ok(Value::Number(a + b)),
                        (Value::Str(a), Value::Str(b)) => Ok(Value::Str(a + &b)),
                        (Value::Str(a), Value::Number(b)) => {
                            let mut s = a;
                            if b.fract() == 0.0 {
                                s.push_str(&format!("{}", b as i64));
                            } else {
                                s.push_str(&format!("{}", b));
                            }
                            Ok(Value::Str(s))
                        }
                        (Value::Number(a), Value::Str(b)) => {
                            let mut s = String::new();
                            if a.fract() == 0.0 {
                                s.push_str(&format!("{}", a as i64));
                            } else {
                                s.push_str(&format!("{}", a));
                            }
                            s.push_str(&b);
                            Ok(Value::Str(s))
                        }
                        _ => Err(PriteError::new(
                            "cannot add these types",
                            "add numbers or strings",
                        )),
                    },
                    BinOp::Sub => num_bin(l, r, |a, b| a - b, "subtract"),
                    BinOp::Mul => num_bin(l, r, |a, b| a * b, "multiply"),
                    BinOp::Div => {
                        if let (Value::Number(a), Value::Number(b)) = (l, r) {
                            if b == 0.0 {
                                return Err(PriteError::new(
                                    "division by zero",
                                    "change the divisor to a non-zero number",
                                ));
                            }
                            Ok(Value::Number(a / b))
                        } else {
                            Err(PriteError::new(
                                "cannot divide these types",
                                "divide numbers",
                            ))
                        }
                    }
                    BinOp::Eq => Ok(Value::Bool(values_equal(&l, &r))),
                    BinOp::Ne => Ok(Value::Bool(!values_equal(&l, &r))),
                    BinOp::Lt => cmp_values(l, r, Cmp::Lt),
                    BinOp::Gt => cmp_values(l, r, Cmp::Gt),
                    BinOp::Le => cmp_values(l, r, Cmp::Le),
                    BinOp::Ge => cmp_values(l, r, Cmp::Ge),
                }
            }
        }
    }

    fn call_func(&mut self, name: &str, args: &[Value]) -> Result<Value, PriteError> {
        // builtins for physics and math
        match name {
            "velocity" => {
                if args.len() != 2 {
                    return Err(PriteError::new("velocity expects 2 arguments", "use velocity(vx, vy)"));
                }
                return Ok(Value::List(vec![args[0].clone(), args[1].clone()]));
            }
            "collide" => {
                if args.len() != 8 {
                    return Err(PriteError::new("collide expects 8 arguments", "use collide(ax,ay,aw,ah,bx,by,bw,bh)"));
                }
                let nums: Result<Vec<f64>, _> = args.iter().map(|v| match v {
                    Value::Number(n) => Ok(*n),
                    _ => Err(()),
                }).collect();
                let n = nums.map_err(|_| PriteError::new("collide expects numbers", "pass numbers"))?;
                let (ax, ay, aw, ah, bx, by, bw, bh) =
                    (n[0], n[1], n[2], n[3], n[4], n[5], n[6], n[7]);
                let hit = ax < bx + bw && ax + aw > bx && ay < by + bh && ay + ah > by;
                return Ok(Value::Bool(hit));
            }
            "apply_gravity" => {
                if args.len() != 2 {
                    return Err(PriteError::new("apply_gravity expects 2 arguments", "use apply_gravity(vy, dt)"));
                }
                match (&args[0], &args[1]) {
                    (Value::Number(vy), Value::Number(dt)) => {
                        let g = match self.env.get("gravity") {
                            Some(Value::Number(g)) => *g,
                            _ => 9.8,
                        };
                        return Ok(Value::Number(vy + g * dt));
                    }
                    _ => return Err(PriteError::new("apply_gravity expects numbers", "pass numbers")),
                }
            }
            "move" => {
                let nums: Result<Vec<f64>, _> = args.iter().map(|v| match v {
                    Value::Number(n) => Ok(*n),
                    _ => Err(()),
                }).collect();
                let n = nums.map_err(|_| PriteError::new("move expects numbers", "pass numbers"))?;
                let (x, y, vx, vy, dt) = match n.len() {
                    4 => (n[0], n[1], n[2], n[3], 1.0),
                    5 => (n[0], n[1], n[2], n[3], n[4]),
                    _ => return Err(PriteError::new("move expects 4 or 5 arguments", "use move(x, y, vx, vy) or move(x, y, vx, vy, dt)")),
                };
                return Ok(Value::List(vec![Value::Number(x + vx * dt), Value::Number(y + vy * dt)]));
            }
            "abs" => {
                if args.len() != 1 { return Err(PriteError::new("abs expects 1 argument", "use abs(x)")); }
                if let Value::Number(n) = args[0] { return Ok(Value::Number(n.abs())); }
                return Err(PriteError::new("abs expects a number", "pass a number"));
            }
            "sqrt" => {
                if args.len() != 1 { return Err(PriteError::new("sqrt expects 1 argument", "use sqrt(x)")); }
                if let Value::Number(n) = args[0] { return Ok(Value::Number(n.sqrt())); }
                return Err(PriteError::new("sqrt expects a number", "pass a number"));
            }
            "ai_chat" => {
                if args.len() != 1 { return Err(PriteError::new("ai_chat expects 1 argument", "use ai_chat(prompt)")); }
                let p = match &args[0] { Value::Str(s) => s.clone(), other => format!("{}", other) };
                return Ok(Value::Str(ai_chat_response(&p)));
            }
            "ai_generate" => {
                if args.len() != 1 { return Err(PriteError::new("ai_generate expects 1 argument", "use ai_generate(topic)")); }
                let t = match &args[0] { Value::Str(s) => s.clone(), other => format!("{}", other) };
                return Ok(Value::Str(ai_generate_text(&t)));
            }
            "ai_help" => {
                if args.len() != 1 { return Err(PriteError::new("ai_help expects 1 argument", "use ai_help(code)")); }
                let c = match &args[0] { Value::Str(s) => s.clone(), other => format!("{}", other) };
                return Ok(Value::Str(ai_help_suggestion(&c)));
            }
            "ai_chase" => {
                // ai_chase(ex, ey, px, py, speed)
                if args.len() < 4 { return Err(PriteError::new("ai_chase expects 4 or 5 arguments", "use ai_chase(ex,ey,px,py)")); }
                let nums: Result<Vec<f64>, _> = args.iter().take(4).map(|v| match v { Value::Number(n) => Ok(*n), _ => Err(()) }).collect();
                let n = nums.map_err(|_| PriteError::new("ai_chase expects numbers", "pass numbers"))?;
                let speed = if args.len() >= 5 { match args[4] { Value::Number(s) => s, _ => 1.0 } } else { 1.0 };
                let dx = n[2] - n[0];
                let dy = n[3] - n[1];
                let dist = (dx*dx+dy*dy).sqrt().max(0.001);
                let nx = n[0] + (dx/dist) * speed;
                let ny = n[1] + (dy/dist) * speed;
                return Ok(Value::List(vec![Value::Number(nx), Value::Number(ny)]));
            }
            "ai_dodge" => {
                if args.len() < 4 { return Err(PriteError::new("ai_dodge expects 4 or 5 arguments", "use ai_dodge(ex,ey,px,py)")); }
                let nums: Result<Vec<f64>, _> = args.iter().take(4).map(|v| match v { Value::Number(n) => Ok(*n), _ => Err(()) }).collect();
                let n = nums.map_err(|_| PriteError::new("ai_dodge expects numbers", "pass numbers"))?;
                let speed = if args.len() >= 5 { match args[4] { Value::Number(s) => s, _ => 1.0 } } else { 1.0 };
                let dx = n[0] - n[2];
                let dy = n[1] - n[3];
                let dist = (dx*dx+dy*dy).sqrt().max(0.001);
                // dodge perpendicular
                let nx = n[0] + (-dy/dist) * speed;
                let ny = n[1] + (dx/dist) * speed;
                return Ok(Value::List(vec![Value::Number(nx), Value::Number(ny)]));
            }
            _ => {}
        }
        let (params, body) = self
            .funcs
            .get(name)
            .cloned()
            .ok_or_else(|| {
                PriteError::new(
                    format!("undefined function '{}'", name),
                    format!("define it first with 'func {} {{ ... }}'", name),
                )
            })?;
        if params.len() != args.len() {
            return Err(PriteError::new(
                format!(
                    "function '{}' expects {} arguments but got {}",
                    name,
                    params.len(),
                    args.len()
                ),
                "check the call arguments",
            ));
        }
        // bind params
        let saved: Vec<(String, Option<Value>)> = params
            .iter()
            .map(|p| (p.clone(), self.env.get(p).cloned()))
            .collect();
        for (p, a) in params.iter().zip(args.iter()) {
            self.env.insert(p.clone(), a.clone());
        }
        let res = self.run(&body);
        // restore
        for (p, old) in saved {
            match old {
                Some(v) => {
                    self.env.insert(p, v);
                }
                None => {
                    self.env.remove(&p);
                }
            }
        }
        res?;
        Ok(Value::None)
    }

    fn update_particles(&mut self, dt: f64) {
        let g = match self.env.get("gravity") {
            Some(Value::Number(n)) => *n,
            _ => 9.8,
        };
        for p in self.particles.iter_mut() {
            p.vy += g * 30.0 * dt;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.vx *= 0.98;
            p.life -= dt;
        }
        self.particles.retain(|p| p.life > 0.0);
    }

    fn draw_particles(&mut self) {
        let parts: Vec<Particle> = self.particles.clone();
        if let Some(buf) = &mut self.frame {
            for p in &parts {
                let x = p.x as i32;
                let y = p.y as i32;
                if x >= 0 && y >= 0 && (x as usize) < self.fw && (y as usize) < self.fh {
                    buf[y as usize * self.fw + x as usize] = p.color;
                }
            }
        }
    }
}

#[derive(Copy, Clone)]
enum Cmp {
    Lt,
    Gt,
    Le,
    Ge,
}

fn cmp_values(l: Value, r: Value, c: Cmp) -> Result<Value, PriteError> {
    match (l, r) {
        (Value::Number(a), Value::Number(b)) => {
            let res = match c {
                Cmp::Lt => a < b,
                Cmp::Gt => a > b,
                Cmp::Le => a <= b,
                Cmp::Ge => a >= b,
            };
            Ok(Value::Bool(res))
        }
        (Value::Str(a), Value::Str(b)) => {
            use std::cmp::Ordering;
            let ord = a.cmp(&b);
            let res = match c {
                Cmp::Lt => ord == Ordering::Less,
                Cmp::Gt => ord == Ordering::Greater,
                Cmp::Le => ord != Ordering::Greater,
                Cmp::Ge => ord != Ordering::Less,
            };
            Ok(Value::Bool(res))
        }
        _ => Err(PriteError::new(
            "cannot compare these types",
            "compare numbers or strings",
        )),
    }
}

fn num_bin(
    l: Value,
    r: Value,
    f: fn(f64, f64) -> f64,
    verb: &str,
) -> Result<Value, PriteError> {
    match (l, r) {
        (Value::Number(a), Value::Number(b)) => Ok(Value::Number(f(a, b))),
        _ => Err(PriteError::new(
            format!("cannot {} these types", verb),
            "use numbers",
        )),
    }
}

fn values_equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x == y,
        (Value::Str(x), Value::Str(y)) => x == y,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::None, Value::None) => true,
        _ => false,
    }
}



fn to_i(v: Value) -> i32 {
    match v {
        Value::Number(n) => n as i32,
        _ => 0,
    }
}

fn to_color(r: &Value, g: &Value, b: &Value) -> u32 {
    let (mut rv, mut gv, mut bv) = (0i32, 0i32, 0i32);
    if let Value::Number(n) = r { rv = n.clamp(0.0, 255.0) as i32; }
    if let Value::Number(n) = g { gv = n.clamp(0.0, 255.0) as i32; }
    if let Value::Number(n) = b { bv = n.clamp(0.0, 255.0) as i32; }
    ((rv as u32) << 16) | ((gv as u32) << 8) | (bv as u32)
}

fn color_from_eff(eff: &str) -> u32 {
    match eff {
        "explosion" => 0xFF5500,
        "spark" => 0xFFFFAA,
        "smoke" => 0x888888,
        _ => 0xFFFFFF,
    }
}


fn shade_color(color: u32, factor: f32) -> u32 {
    let r = ((color >> 16) & 0xFF) as f32 * factor;
    let g = ((color >> 8) & 0xFF) as f32 * factor;
    let b = (color & 0xFF) as f32 * factor;
    let r = r.clamp(0.0, 255.0) as u32;
    let g = g.clamp(0.0, 255.0) as u32;
    let b = b.clamp(0.0, 255.0) as u32;
    (r << 16) | (g << 8) | b
}

fn add_cube(tris: &mut Vec<Tri>, lines: &mut Vec<([f32; 3], [f32; 3])>, x: f32, y: f32, z: f32, s: f32, color: u32) {
    let x2 = x + s;
    let y2 = y + s;
    let z2 = z + s;
    let c = [
        [x, y, z],
        [x2, y, z],
        [x2, y2, z],
        [x, y2, z],
        [x, y, z2],
        [x2, y, z2],
        [x2, y2, z2],
        [x, y2, z2],
    ];
    let top = shade_color(color, 1.25);
    let front = color;
    let side = shade_color(color, 0.7);
    let back = shade_color(color, 0.55);
    let bottom = shade_color(color, 0.45);
    let push = |tri_list: &mut Vec<Tri>, a: usize, b: usize, cc: usize, col: u32| {
        tri_list.push(Tri { a: c[a], b: c[b], c: c[cc], color: col });
    };
    // front (z)
    push(tris, 0, 1, 2, front); push(tris, 0, 2, 3, front);
    // back (z2)
    push(tris, 4, 6, 5, back); push(tris, 4, 7, 6, back);
    // left (x)
    push(tris, 0, 3, 7, side); push(tris, 0, 7, 4, side);
    // right (x2)
    push(tris, 1, 5, 6, side); push(tris, 1, 6, 2, side);
    // bottom (y)
    push(tris, 0, 4, 5, bottom); push(tris, 0, 5, 1, bottom);
    // top (y2)
    push(tris, 3, 2, 6, top); push(tris, 3, 6, 7, top);

    // shadow on ground
    let shadow = 0x1A1A1A;
    let sx1 = x - 0.2; let sz1 = z - 0.2;
    let sx2 = x2 + 0.2; let sz2 = z2 + 0.2;
    tris.push(Tri { a: [sx1, 0.01, sz1], b: [sx2, 0.01, sz1], c: [sx2, 0.01, sz2], color: shadow });
    tris.push(Tri { a: [sx1, 0.01, sz1], b: [sx2, 0.01, sz2], c: [sx1, 0.01, sz2], color: shadow });

    // outline edges
    let edges = [
        (0,1),(1,2),(2,3),(3,0),
        (4,5),(5,6),(6,7),(7,4),
        (0,4),(1,5),(2,6),(3,7),
    ];
    for (a,b) in edges {
        lines.push((c[a], c[b]));
    }
}

fn add_ground(tris: &mut Vec<Tri>) {
    let s = 20.0f32;
    let c = 0x8B4513;
    tris.push(Tri { a: [-s, 0.0, -s], b: [s, 0.0, -s], c: [s, 0.0, s], color: c });
    tris.push(Tri { a: [-s, 0.0, -s], b: [s, 0.0, s], c: [-s, 0.0, s], color: c });
}

fn add_sphere(tris: &mut Vec<Tri>, cx: f32, cy: f32, cz: f32, r: f32, color: u32) {
    let u = 12i32;
    let v = 6i32;
    let light = [0.4f32, 0.8, 0.6];
    for i in 0..u {
        for j in 0..v {
            let (i0, i1) = (i as f32, (i + 1) as f32);
            let (j0, j1) = (j as f32, (j + 1) as f32);
            let make = |iu: f32, iv: f32| -> [f32; 3] {
                let theta = (iu / u as f32) * std::f32::consts::PI * 2.0;
                let phi = (iv / v as f32) * std::f32::consts::PI;
                [
                    cx + r * phi.sin() * theta.cos(),
                    cy + r * phi.cos(),
                    cz + r * phi.sin() * theta.sin(),
                ]
            };
            let p00 = make(i0, j0);
            let p10 = make(i1, j0);
            let p01 = make(i0, j1);
            let p11 = make(i1, j1);
            // shade each tri
            for (a,b,c) in [(p00,p10,p11),(p00,p11,p01)] {
                let n = normal(a,b,c);
                let dot = (n[0]*light[0]+n[1]*light[1]+n[2]*light[2]).clamp(0.3,1.0);
                let col = shade_color(color, dot);
                tris.push(Tri { a, b, c, color: col });
            }
        }
    }
}

fn normal(a: [f32;3], b:[f32;3], c:[f32;3]) -> [f32;3] {
    let ux = b[0]-a[0]; let uy = b[1]-a[1]; let uz = b[2]-a[2];
    let vx = c[0]-a[0]; let vy = c[1]-a[1]; let vz = c[2]-a[2];
    let nx = uy*vz - uz*vy;
    let ny = uz*vx - ux*vz;
    let nz = ux*vy - uy*vx;
    let len = (nx*nx+ny*ny+nz*nz).sqrt().max(1e-6);
    [nx/len, ny/len, nz/len]
}

fn barycentric(px: f32, py: f32, a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> (f32, f32, f32) {
    let v0 = [b[0] - a[0], b[1] - a[1]];
    let v1 = [c[0] - a[0], c[1] - a[1]];
    let v2 = [px - a[0], py - a[1]];
    let d00 = v0[0] * v0[0] + v0[1] * v0[1];
    let d01 = v0[0] * v1[0] + v0[1] * v1[1];
    let d11 = v1[0] * v1[0] + v1[1] * v1[1];
    let d20 = v2[0] * v0[0] + v2[1] * v0[1];
    let d21 = v2[0] * v1[0] + v2[1] * v1[1];
    let denom = d00 * d11 - d01 * d01;
    if denom.abs() < 1e-8 {
        return (-1.0, -1.0, -1.0);
    }
    let v = (d11 * d20 - d01 * d21) / denom;
    let w = (d00 * d21 - d01 * d20) / denom;
    let u = 1.0 - v - w;
    (u, v, w)
}


fn rasterize_tri(buffer: &mut [u32], zbuf: &mut [f32], w: usize, h: usize, pts: [[f32; 2]; 3], zs: [f32; 3], color: u32) {
    let minx = pts.iter().map(|p| p[0]).fold(f32::INFINITY, f32::min).floor() as i32;
    let maxx = pts.iter().map(|p| p[0]).fold(f32::NEG_INFINITY, f32::max).ceil() as i32;
    let miny = pts.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min).floor() as i32;
    let maxy = pts.iter().map(|p| p[1]).fold(f32::NEG_INFINITY, f32::max).ceil() as i32;
    for y in miny..=maxy {
        for x in minx..=maxx {
            if x < 0 || y < 0 || x as usize >= w || y as usize >= h { continue; }
            let (u, v, ww) = barycentric(x as f32 + 0.5, y as f32 + 0.5, pts[0], pts[1], pts[2]);
            if u >= 0.0 && v >= 0.0 && ww >= 0.0 {
                let z = u * zs[0] + v * zs[1] + ww * zs[2];
                let idx = y as usize * w + x as usize;
                if z < zbuf[idx] {
                    zbuf[idx] = z;
                    buffer[idx] = color;
                }
                // count writes via separate atomic

            }
        }
    }
}

fn render_tris(buffer: &mut [u32], zbuf: &mut [f32], tris: &[Tri], w: usize, h: usize, player: &(f64, f64, f64), yaw: f64, pitch: f64) {
    let cam_y = player.1 as f32 + 1.6;
    let (sy, cy) = (yaw.sin() as f32, yaw.cos() as f32);
    let (sp, cp) = (pitch.sin() as f32, pitch.cos() as f32);
    let scale = (h as f32) * 0.5;
    let near = 0.1f32;
    for tri in tris {
        let verts = [tri.a, tri.b, tri.c];
        let mut pts = [[0.0f32; 3]; 3];
        let mut ok = true;
        for i in 0..3 {
            let v = verts[i];
            let x = v[0] - player.0 as f32;
            let y = v[1] - cam_y;
            let z = v[2] - player.2 as f32;
            // yaw
            let (x1, z1) = (x * cy - z * sy, x * sy + z * cy);
            // pitch
            let y2 = y * cp - z1 * sp;
            let z2 = y * sp + z1 * cp;
            let x2 = x1;
            if z2 <= near { ok = false; break; }
            pts[i] = [x2, y2, z2];
        }
        if !ok { continue; }
        let mut scr = [[0.0f32; 2]; 3];
        let mut zs = [0.0f32; 3];
        for i in 0..3 {
            let z = pts[i][2];
            zs[i] = z;
            scr[i][0] = w as f32 / 2.0 + pts[i][0] / z * scale;
            scr[i][1] = h as f32 / 2.0 - pts[i][1] / z * scale;
        }
        rasterize_tri(buffer, zbuf, w, h, scr, zs, tri.color);
    }

}


fn render_lines(buffer: &mut [u32], lines: &[([f32; 3], [f32; 3])], w: usize, h: usize, player: &(f64, f64, f64), yaw: f64, pitch: f64) {
    let cam_y = player.1 as f32 + 1.6;
    let (sy, cy) = (yaw.sin() as f32, yaw.cos() as f32);
    let (sp, cp) = (pitch.sin() as f32, pitch.cos() as f32);
    let scale = (h as f32) * 0.5;
    let near = 0.1f32;
    for (a, b) in lines {
        // transform a
        let mut pa = [0.0f32; 3];
        let mut pb = [0.0f32; 3];
        let mut oka = true;
        let mut okb = true;
        for (i, v) in [a, b].iter().enumerate() {
            let x = v[0] - player.0 as f32;
            let y = v[1] - cam_y;
            let z = v[2] - player.2 as f32;
            let (x1, z1) = (x * cy - z * sy, x * sy + z * cy);
            let y2 = y * cp - z1 * sp;
            let z2 = y * sp + z1 * cp;
            let pt = [x1, y2, z2];
            if z2 <= near { if i == 0 { oka = false; } else { okb = false; } }
            if i == 0 { pa = pt; } else { pb = pt; }
        }
        if !oka || !okb { continue; }
        let sa = [w as f32 / 2.0 + pa[0] / pa[2] * scale, h as f32 / 2.0 - pa[1] / pa[2] * scale];
        let sb = [w as f32 / 2.0 + pb[0] / pb[2] * scale, h as f32 / 2.0 - pb[1] / pb[2] * scale];
        // Bresenham
        let mut x0 = sa[0] as i32;
        let mut y0 = sa[1] as i32;
        let x1 = sb[0] as i32;
        let y1 = sb[1] as i32;
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        loop {
            if x0 >= 0 && y0 >= 0 && (x0 as usize) < w && (y0 as usize) < h {
                buffer[y0 as usize * w + x0 as usize] = 0x000000;
            }
            if x0 == x1 && y0 == y1 { break; }
            let e2 = 2 * err;
            if e2 >= dy { err += dy; x0 += sx; }
            if e2 <= dx { err += dx; y0 += sy; }
        }
    }
}


fn ai_chat_response(prompt: &str) -> String {
    let p = prompt.to_lowercase();
    if p.contains("hello") || p.contains("hi") {
        "Hello! I am PRiTE AI. How can I help?".to_string()
    } else if p.contains("name") {
        "I am PRiTE, a local AI assistant.".to_string()
    } else if p.contains("game") {
        "Try building a game with world3d and ai_chase for smart enemies.".to_string()
    } else if p.contains("code") || p.contains("help") {
        "Use let, print, if, while, for, func. Keep it simple.".to_string()
    } else {
        "I am a local AI. Ask me about code, games, or stories.".to_string()
    }
}

fn ai_generate_text(topic: &str) -> String {
    let t = topic.to_lowercase();
    if t.contains("story") {
        "Once upon a time, a brave hero entered a dark forest. A glowing cube appeared and whispered: the world is made of code.".to_string()
    } else if t.contains("dialog") || t.contains("dialogue") {
        "Hero: Who are you?\nStranger: I am the keeper of the PRiTE world.\nHero: Can you help me?\nStranger: Follow the light.".to_string()
    } else {
        format!("Generated text about {}: keep going and never give up.", topic)
    }
}

fn ai_help_suggestion(code: &str) -> String {
    if code.contains("let") && !code.contains("=") {
        "Add '=' after variable name: let x = 5".to_string()
    } else if code.contains("print") {
        "Use print to show values: print x".to_string()
    } else if code.contains("if") {
        "Use braces: if cond { ... }".to_string()
    } else {
        "Check syntax and use 'prite run file.prite'.".to_string()
    }
}

fn value_to_source(v: &Value) -> Option<String> {
    match v {
        Value::Number(n) => {
            if n.fract() == 0.0 {
                Some(format!("{}", *n as i64))
            } else {
                Some(format!("{}", n))
            }
        }
        Value::Str(s) => Some(format!("\"{}\"", s)),
        Value::Bool(b) => Some(format!("{}", b)),
        Value::List(items) => {
            let parts: Vec<String> = items.iter().filter_map(value_to_source).collect();
            Some(format!("[{}]", parts.join(" ")))
        }
        _ => None,
    }
}
