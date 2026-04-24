use std::collections::HashMap;

use nannou::prelude::*;

fn main() {
    nannou::app(model).update(update).run();
}

struct Model {
    lines: Vec<(Point2, Point2)>,
}

fn generate_l_system(axiom: &str, rules: &HashMap<char, &str>, iterations: u32) -> String {
    let mut current = String::from(axiom);
    for _ in 0..iterations {
        let mut next_string = String::new();
        for c in current.chars() {
            match rules.get(&c) {
                Some(rule) => next_string.push_str(rule),
                _ => next_string.push(c),
            }
        }
        current = next_string;
    }
    current
}

fn model(app: &App) -> Model {
    app.new_window()
        .size(800, 800)
        .title("Nannou L-System")
        .view(view)
        .build()
        .unwrap();

    let mut rules = HashMap::new();
    rules.insert('X', "F+[[X]-X]-F[-FX]+X");
    rules.insert('F', "FF");

    let instructions = generate_l_system("-X", &rules, 10);
    let mut lines = Vec::new();

    let mut pos = pt2(-350.0, -350.0);
    let mut angle: f32 = PI / 2.0;
    let distance = 0.3;
    let turn_angle: f32 = deg_to_rad(25.0);

    let mut stack: Vec<(Point2, f32)> = Vec::new();

    for command in instructions.chars() {
        match command {
            'F' => {
                let new_pos = pt2(
                    pos.x + angle.cos() * distance,
                    pos.y + angle.sin() * distance,
                );
                lines.push((pos, new_pos));
                pos = new_pos;
            }
            '+' => angle += turn_angle,
            '-' => angle -= turn_angle,
            '[' => stack.push((pos, angle)),
            ']' => {
                if let Some((saved_pos, saved_angle)) = stack.pop() {
                    pos = saved_pos;
                    angle = saved_angle;
                }
            }
            _ => {}
        }
    }

    Model { lines }
}

fn update(_app: &App, _model: &mut Model, _update: Update) {}

fn view(app: &App, model: &Model, frame: Frame) {
    let draw = app.draw();

    draw.background().color(rgb(0.05, 0.05, 0.1));

    for (start, end) in &model.lines {
        draw.line()
            .start(*start)
            .end(*end)
            .weight(1.5)
            .color(LIGHTSEAGREEN);
    }

    draw.to_frame(app, &frame).unwrap();
}
