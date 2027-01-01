/// The words of a text with tags, each block in its line.
pub(super) fn plain(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find(['<', '&']) {
        out.push_str(&rest[..start]);
        rest = &rest[start..];
        let end = if rest.starts_with('<') { rest.find('>') } else { entity_end(rest) };
        let Some(end) = end else {
            // Only a sign, and not the start of anything.
            out.push_str(&rest[..1]);
            rest = &rest[1..];
            continue;
        };
        let inside = &rest[1..end];
        if rest.starts_with('<') {
            tag(inside, &mut out);
        } else {
            out.push_str(&entity(inside));
        }
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    let lines: Vec<_> = out.lines().map(|line| line.trim().to_owned()).collect();
    lines.join("\n").trim().to_owned()
}

fn tag(inside: &str, out: &mut String) {
    let is_end = inside.starts_with('/');
    let name = inside.trim_start_matches('/');
    let name = name.split([' ', '/', '\n']).next().unwrap_or_default().to_lowercase();
    let is_empty = out.is_empty() || out.ends_with('\n');
    match name.as_str() {
        "br" => out.push('\n'),
        "hr" => out.push_str(if is_empty { "--\n" } else { "\n--\n" }),
        "li" if !is_end => out.push_str(if is_empty { "• " } else { "\n• " }),
        "div" | "p" | "li" | "tr" | "h1" | "h2" | "h3" | "h4" | "ul" | "ol" if !is_empty => {
            out.push('\n');
        }
        "td" | "th" if is_end => out.push(' '),
        _ => {}
    }
}

/// An entity is short, and has only letters and numbers.
fn entity_end(text: &str) -> Option<usize> {
    let end = text.find(';').filter(|end| *end <= 10)?;
    let is_name = |letter: char| letter.is_ascii_alphanumeric() || letter == '#';
    text[1..end].chars().all(is_name).then_some(end)
}

fn entity(name: &str) -> String {
    let known = match name {
        "amp" => "&",
        "lt" => "<",
        "gt" => ">",
        "quot" => "\"",
        "apos" => "'",
        "nbsp" => " ",
        _ => "",
    };
    if !known.is_empty() {
        return known.to_owned();
    }
    let code = name.strip_prefix('#').and_then(|code| {
        let hex = code.strip_prefix(['x', 'X']);
        hex.map_or_else(|| code.parse().ok(), |hex| u32::from_str_radix(hex, 16).ok())
    });
    code.and_then(char::from_u32).map_or_else(|| ["&", name, ";"].concat(), String::from)
}
