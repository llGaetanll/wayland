use wig::Color;
use wig::Element;
use wig::Node;
use wig::Position;
use wig::Style;

pub fn card() -> Node {
    Node {
        id: "card".into(),
        element: Element::Box,
        style: Style {
            width: Some(320.0),
            height: Some(200.0),
            border_radius: 16.0,
            background: Some(Color::rgb(236, 236, 240)),
            ..Style::default()
        },
        children: vec![
            Node {
                id: "swatch".into(),
                element: Element::Box,
                style: Style {
                    width: Some(96.0),
                    height: Some(64.0),
                    border_radius: 12.0,
                    background: Some(Color::rgb(200, 75, 49)),
                    position: Position::at(24.0, 24.0),
                    ..Style::default()
                },
                children: Vec::new(),
            },
            Node {
                id: "label".into(),
                element: Element::Text("wig".into()),
                style: Style {
                    position: Position::at(24.0, 160.0),
                    ..Style::default()
                },
                children: Vec::new(),
            },
        ],
    }
}
