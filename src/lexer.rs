use crate::error::PriteError;
use crate::token::Token;

pub fn tokenize(src: &str) -> Result<Vec<Token>, PriteError> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = src.chars().collect();
    let mut i = 0;
    let n = chars.len();
    let mut at_line_start = true;

    while i < n {
        let c = chars[i];
        if c == '\n' {
            if !at_line_start && !matches!(tokens.last(), Some(Token::Newline) | None) {
                tokens.push(Token::Newline);
            }
            at_line_start = true;
            i += 1;
            continue;
        }
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c == '#' {
            while i < n && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '/' && i + 1 < n && chars[i + 1] == '/' {
            while i < n && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        at_line_start = false;

        if c.is_alphabetic() || c == '_' {
            let start = i;
            while i < n && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let tok = match word.as_str() {
                "let" => Token::Let,
                "print" => Token::Print,
                "if" => Token::If,
                "else" => Token::Else,
                "while" => Token::While,
                "for" => Token::For,
                "in" => Token::In,
                "func" => Token::Func,
                "input" => Token::Input,
                "ai" => Token::Ai,
                "app" => Token::App,
                "mobile" => Token::Mobile,
                "desktop" => Token::Desktop,
                "database" => Token::Database,
                "table" => Token::Table,
                "data" => Token::Data,
                "host" => Token::Host,
                "join" => Token::Join,
                "send" => Token::Send,
                "gamepad" => Token::Gamepad,
                "video" => Token::Video,
                "camera" => Token::Camera,
                "world3d" => Token::World3D,
                "cube" => Token::Cube,
                "sphere" => Token::Sphere,
                "ground" => Token::Ground,
                "place" => Token::Place,
                "break" => Token::Break,
                "player3d" => Token::Player3D,
                "move3d" => Token::Move3D,
                "jump" => Token::Jump,
                "make" => Token::Make,
                "website" => Token::Website,
                "page" => Token::Page,
                "text" => Token::Text,
                "model3d" => Token::Model3D,
                "button" => Token::Button,
                "image" => Token::Image,
                "link" => Token::Link,
                "shop" => Token::Shop,
                "product" => Token::Product,
                "price" => Token::Price,
                "cart" => Token::Cart,
                "buy" => Token::Buy,
                "blog" => Token::Blog,
                "post" => Token::Post,
                "portfolio" => Token::Portfolio,
                "gallery" => Token::Gallery,
                "style" => Token::Style,
                "color" => Token::Color,
                "background" => Token::Background,
                "font" => Token::Font,
                "serve" => Token::Serve,
                "server" => Token::Server,
                "alert" => Token::Alert,
                "toggle" => Token::Toggle,
                "onclick" => Token::OnClick,
                "onhover" => Token::OnHover,
                "field" => Token::Field,
                "window" => Token::Window,
                "clear" => Token::Clear,
                "rect" => Token::Rect,
                "circle" => Token::Circle,
                "line" => Token::Line,
                "pixel" => Token::Pixel,
                "play" => Token::Play,
                "sound" => Token::Sound,
                "spawn" => Token::Spawn,
                "particles" => Token::Particles,
                "save" => Token::Save,
                "load" => Token::Load,
                "at" => Token::At,
                "true" => Token::True,
                "false" => Token::False,
                _ => Token::Ident(word),
            };
            tokens.push(tok);
            continue;
        }
        if c.is_ascii_digit() || (c == '.' && i + 1 < n && chars[i + 1].is_ascii_digit()) {
            let start = i;
            let mut seen_dot = false;
            while i < n && (chars[i].is_ascii_digit() || (chars[i] == '.' && !seen_dot)) {
                if chars[i] == '.' {
                    seen_dot = true;
                }
                i += 1;
            }
            let num: String = chars[start..i].iter().collect();
            let val: f64 = num.parse().map_err(|_| {
                PriteError::new("invalid number", "use a valid number like 42 or 3.14")
            })?;
            tokens.push(Token::Number(val));
            continue;
        }
        if c == '"' {
            i += 1;
            let mut s = String::new();
            while i < n && chars[i] != '"' {
                if chars[i] == '\\' {
                    i += 1;
                    if i >= n {
                        return Err(PriteError::new(
                            "unterminated string",
                            "close the string with a matching quote",
                        ));
                    }
                    match chars[i] {
                        'n' => s.push('\n'),
                        't' => s.push('\t'),
                        '"' => s.push('"'),
                        '\\' => s.push('\\'),
                        other => s.push(other),
                    }
                    i += 1;
                } else {
                    s.push(chars[i]);
                    i += 1;
                }
            }
            if i >= n {
                return Err(PriteError::new(
                    "unterminated string",
                    "close the string with a matching quote",
                ));
            }
            i += 1; // closing quote
            tokens.push(Token::Str(s));
            continue;
        }

        // two-char operators
        if i + 1 < n {
            let two: String = chars[i..i + 2].iter().collect();
            let tok = match two.as_str() {
                "==" => Some(Token::EqEq),
                "!=" => Some(Token::NotEq),
                "<=" => Some(Token::LtEq),
                ">=" => Some(Token::GtEq),
                _ => None,
            };
            if let Some(t) = tok {
                tokens.push(t);
                i += 2;
                continue;
            }
        }

        let tok = match c {
            '+' => Token::Plus,
            '-' => Token::Minus,
            '*' => Token::Star,
            '/' => Token::Slash,
            '<' => Token::Lt,
            '>' => Token::Gt,
            '=' => Token::Assign,
            '(' => Token::LParen,
            ')' => Token::RParen,
            '{' => Token::LBrace,
            '}' => Token::RBrace,
            '[' => Token::LBracket,
            ']' => Token::RBracket,
            ';' => Token::Newline,
            ',' => Token::Comma,
            _ => {
                return Err(PriteError::new(
                    format!("unexpected character '{}'", c),
                    "remove it or use a valid symbol",
                ))
            }
        };
        tokens.push(tok);
        i += 1;
    }

    if !matches!(tokens.last(), Some(Token::Newline) | None) {
        tokens.push(Token::Newline);
    }
    tokens.push(Token::Eof);
    Ok(tokens)
}
