use wig::Animation;
use wig::Color;
use wig::Element;
use wig::Node;
use wig::Position;
use wig::Style;

pub fn opening() -> Animation {
    match Animation::new(vec![card(0.0), card(1.0)]) {
        Ok(animation) => animation,
        Err(err) => unreachable!("the keyframes are built from one function: {err}"),
    }
}

fn card(at: f64) -> Node {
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
                    width: Some(96.0 + 64.0 * at),
                    height: Some(64.0),
                    border_radius: 12.0,
                    background: Some(if at < 0.5 {
                        Color::rgb(200, 75, 49)
                    } else {
                        Color::rgb(49, 110, 200)
                    }),
                    position: Position::at(24.0, 24.0 + 40.0 * at),
                    ..Style::default()
                },
                children: Vec::new(),
            },
            Node {
                id: "label".into(),
                element: Element::Text("wig".into()),
                style: Style {
                    opacity: at,
                    position: Position::at(24.0, 160.0),
                    ..Style::default()
                },
                children: Vec::new(),
            },
        ],
    }
}
