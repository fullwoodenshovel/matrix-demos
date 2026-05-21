use std::sync::Mutex;

use macroquad::prelude::*;
use common_matrix::prelude::*;

#[macroquad::main(conf)]
async fn main() {
    default_main(vec![Box::new(select_vecs), Box::new(decompose_vec), Box::new(interactive_decomposition)]).await;
}

static VEC1: Mutex<Vec2> = Mutex::new(vec2(3.0, 4.0));
static VEC2: Mutex<Vec2> = Mutex::new(vec2(5.0, 3.0));

fn select_vecs(frame_data: FrameData) -> bool {
    static SELECTED: Mutex<Option<usize>> = Mutex::new(None);

    let v1 = VEC1.lock().unwrap();
    let v2 = VEC2.lock().unwrap();
    let mut selected = SELECTED.lock().unwrap();

    let transform = frame_data.transform;

    display_background(transform);
    transform.point_of_interest(vec2(-3.0, -3.0));
    transform.point_of_interest(vec2(3.0, 3.0));

    display_vec_with_col(*v1, transform, &format!("({:.1}, {:.1})", v1.x, v1.y), RED);
    display_vec_with_col(*v2, transform, &format!("({:.1}, {:.1})", v2.x, v2.y), GOLD);

    if !frame_data.whiteboard.is_enabled() && is_mouse_button_down(MouseButton::Left) {
        let result = selected.unwrap_or_else(|| {
            let d1 = transform.world_to_screen(*v1).distance(mouse_vec());
            let d2 = transform.world_to_screen(*v2).distance(mouse_vec());
            if d1 > d2 { 2 } else { 1 }
        });

        *selected = Some(result);
        
        let mut v = if result == 1 { v1 } else { v2 };
        *v = transform.screen_to_world(mouse_vec());
    } else {
        *selected = None
    }

    frame_data.time > 0.0
}

fn decompose_vec(frame_data: FrameData) -> bool {
    let transform = frame_data.transform;
    let mut check = FrameCheck::new(frame_data.time);

    display_background(transform);
    transform.point_of_interest(vec2(-3.0, -3.0));
    transform.point_of_interest(vec2(3.0, 3.0));
    display_vec(vec2(3.0, 5.0), transform, "");

    if let Some(frac) = check.smooth_test(1.5) {
        display_vec_offset(frac * vec2(-3.0, 0.0), vec2(3.0, 5.0), transform, "");
        display_vec_offset(frac * vec2(0.0, -5.0), vec2(3.0, 5.0), transform, "");
    } else if let Some(frac) = check.smooth_test(2.0) {
        display_vec_offset((1.0 - frac) * vec2(-3.0, 0.0), vec2((1.0 - frac) * 3.0, 5.0), transform, "");
        display_vec_offset((1.0 - frac) * vec2(0.0, -5.0), vec2(3.0, (1.0 - frac) * 5.0), transform, "");
        display_point(vec2(0.0, 5.0), transform, "5.0", RED, frac * 5.0);
        display_point(vec2(3.0, 0.0), transform, "3.0", RED, frac * 5.0);
    }
    check.frames_finished()
}

fn interactive_decomposition(frame_data: FrameData) -> bool {
    static VEC: Mutex<Vec2> = Mutex::new(vec2(3.0, 5.0));
    let mut vec = VEC.lock().unwrap();
    let transform = frame_data.transform;

    display_background(transform);
    transform.point_of_interest(vec2(-3.0, -3.0));
    transform.point_of_interest(vec2(3.0, 3.0));
    display_vec(*vec, transform, "");
    display_point(vec2(0.0, vec.y), transform, &format!("{:.1}", vec.y), RED, 5.0);
    display_point(vec2(vec.x, 0.0), transform, &format!("{:.1}", vec.x), RED, 5.0);

    if !frame_data.whiteboard.is_enabled() && is_mouse_button_down(MouseButton::Left) {
        *vec = transform.screen_to_world(mouse_vec())
    }

    frame_data.time > 0.0
}