use std::fmt::Write;

use crate::color::Color;
use crate::defaults::FONT_ASCENT;
use crate::defaults::FONT_FAMILY;
use crate::defaults::FONT_SIZE;
use crate::defaults::TEXT_COLOR;
use crate::element::Element;
use crate::node::Node;

pub fn to_svg(root: &Node) -> String {
    let width = root.style.width.unwrap_or_default();
    let height = root.style.height.unwrap_or_default();

    let mut out = String::new();
    let _ = writeln!(
        out,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}">"#
    );
    push_node(root, &mut out, 1);
    out.push_str("</svg>\n");

    out
}

fn push_node(node: &Node, out: &mut String, depth: usize) {
    let pad = "  ".repeat(depth);
    let position = node.style.position;
    let opacity = if node.style.opacity < 1.0 {
        format!(r#" opacity="{}""#, node.style.opacity)
    } else {
        String::new()
    };
    let _ = writeln!(
        out,
        r#"{pad}<g id="{}" transform="translate({}, {})"{opacity}>"#,
        escape(&node.id),
        position.x,
        position.y
    );

    if let (Some(background), Some(width), Some(height)) = (
        visible(node.style.background),
        node.style.width,
        node.style.height,
    ) {
        let _ = writeln!(
            out,
            r#"{pad}  <rect width="{width}" height="{height}" rx="{}" fill="rgb({}, {}, {})" fill-opacity="{}"/>"#,
            node.style.border_radius, background.r, background.g, background.b, background.a
        );
    }

    match &node.element {
        Element::Box => {
            for child in &node.children {
                push_node(child, out, depth + 1);
            }
        }
        Element::Text(text) => {
            let _ = writeln!(
                out,
                r#"{pad}  <text x="0" y="{}" font-family="{FONT_FAMILY}" font-size="{FONT_SIZE}" fill="rgb({}, {}, {})">{}</text>"#,
                FONT_SIZE * FONT_ASCENT,
                TEXT_COLOR.r,
                TEXT_COLOR.g,
                TEXT_COLOR.b,
                escape(text)
            );
        }
    }

    let _ = writeln!(out, "{pad}</g>");
}

fn visible(background: Option<Color>) -> Option<Color> {
    background.filter(|colour| colour.a > 0.0)
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use crate::color::Color;
    use crate::element::Element;
    use crate::node::Node;
    use crate::position::Position;
    use crate::style::Style;
    use crate::svg::to_svg;

    #[test]
    fn renders_a_box_with_a_text_child() {
        let tree = Node {
            id: "root".into(),
            element: Element::Box,
            style: Style {
                width: Some(40.0),
                height: Some(20.0),
                border_radius: 4.0,
                background: Some(Color::rgb(255, 0, 0)),
                position: Position::default(),
                ..Style::default()
            },
            children: vec![Node {
                id: "greeting".into(),
                element: Element::Text("hi".into()),
                style: Style {
                    position: Position::at(2.0, 3.0),
                    ..Style::default()
                },
                children: Vec::new(),
            }],
        };

        assert_eq!(
            to_svg(&tree),
            concat!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"40\" height=\"20\" viewBox=\"0 0 40 20\">\n",
                "  <g id=\"root\" transform=\"translate(0, 0)\">\n",
                "    <rect width=\"40\" height=\"20\" rx=\"4\" fill=\"rgb(255, 0, 0)\" fill-opacity=\"1\"/>\n",
                "    <g id=\"greeting\" transform=\"translate(2, 3)\">\n",
                "      <text x=\"0\" y=\"12.67\" font-family=\"'Liberation Sans', 'DejaVu Sans', sans-serif\" font-size=\"14\" fill=\"rgb(0, 0, 0)\">hi</text>\n",
                "    </g>\n",
                "  </g>\n",
                "</svg>\n",
            )
        );
    }
}
