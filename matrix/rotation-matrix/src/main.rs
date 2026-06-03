use std::sync::{Mutex, MutexGuard};

use macroquad::prelude::*;
use common_matrix::{common::{mat2::{I, Mat2}, whiteboard::Whiteboard}, prelude::*};

#[macroquad::main(conf)]
async fn main() {
    default_main(vec![
        Box::new(select_vecs),
        Box::new(mat_mul),
        Box::new(interactive_mul),
        Box::new(select_angle),
        Box::new(rot_mul),
        Box::new(interactive_rot),
        Box::new(decomposition),
        Box::new(static_decomposition),
    ], Config { start_whiteboard: false, whiteboard_overlay: false }).await;
}

static VECS: Mutex<[Vec2; 3]> = Mutex::new([vec2(2.0, 1.0), vec2(-1.0, 2.0), vec2(2.0, 3.0)]);

fn process_vec_change(whiteboard: &Whiteboard, transform: &Transform, mut vecs: MutexGuard<[Vec2; 3]>, accept_last: bool) {
    static SELECTED: Mutex<Option<usize>> = Mutex::new(None);

    let mut selected = SELECTED.lock().unwrap();

    if !whiteboard.enabled && is_mouse_button_down(MouseButton::Left) {
        let result = selected.unwrap_or_else(|| {
            let mut d = f32::INFINITY;
            let mut index = 0;
            for (i, vec) in vecs.iter().enumerate() {
                if i == 2 && !accept_last { continue; }
                let curr = transform.world_to_screen(*vec).distance(mouse_vec());
                if curr < d {
                    index = i;
                    d = curr;
                }
            }
            index
        });

        *selected = Some(result);
        
        vecs[result] = transform.screen_to_world(mouse_vec());
    } else if let Some(result) = *selected {
        vecs[result] = (vecs[result] * 10.0 + vec2(0.5, 0.5)).floor() / 10.0;
        *selected = None
    }
}

fn process_rot_change(whiteboard: &Whiteboard, transform: &Transform, mut vecs: MutexGuard<[Vec2; 3]>, accept_last: bool) {
    static SELECTED: Mutex<Option<usize>> = Mutex::new(None);

    let mut selected = SELECTED.lock().unwrap();

    if !whiteboard.enabled && is_mouse_button_down(MouseButton::Left) {
        let result = selected.unwrap_or_else(|| {
            let mut d = f32::INFINITY;
            let mut index = 0;
            for (i, vec) in vecs.iter().enumerate() {
                if i == 2 && !accept_last { continue; }
                let curr = transform.world_to_screen(*vec).distance(mouse_vec());
                if curr < d {
                    index = i;
                    d = curr;
                }
            }
            index
        });

        *selected = Some(result);
        
        if result == 0 {
            vecs[0] = transform.screen_to_world(mouse_vec()).normalize();
            vecs[1] = vecs[0].perp();
        } else if result == 1 {
            vecs[1] = transform.screen_to_world(mouse_vec()).normalize();
            vecs[0] = -vecs[1].perp();
        } else {
            vecs[result] = transform.screen_to_world(mouse_vec());
        }
    } else if let Some(result) = *selected {
        if result == 2 {
            vecs[result] = (vecs[result] * 10.0 + vec2(0.5, 0.5)).floor() / 10.0;
        }
        *selected = None
    }

}

fn select_vecs(frame_data: FrameData) -> bool {
    let transform = frame_data.transform;

    let vecs = VECS.lock().unwrap();

    display_background(transform);
    transform.point_of_interest(vec2(-3.0, -3.0));
    transform.point_of_interest(vec2(3.0, 3.0));

    display_vec_with_col(vecs[0], transform, &format!("i: ({:.1}, {:.1})", vecs[0].x, vecs[0].y), GOLD);
    display_vec_with_col(vecs[1], transform, &format!("j: ({:.1}, {:.1})", vecs[1].x, vecs[1].y), GOLD);
    display_vec_with_col(vecs[2], transform, &format!("({:.1}, {:.1})", vecs[2].x, vecs[2].y), RED);

    process_vec_change(frame_data.whiteboard, transform, vecs, true);

    frame_data.time > 0.0
}

fn mat_mul(frame_data: FrameData) -> bool {
    let mut check = FrameCheck::new(frame_data.time);
    let transform = frame_data.transform;
    let vecs = VECS.lock().unwrap();
    let mat = Mat2::new(vecs[0].x, vecs[1].x, vecs[0].y, vecs[1].y);
    let vec = vecs[2];

    display_background(transform);
    if let Some(frac) = check.smooth_test(3.0) {
        let mult = mat * frac + I * (1.0 - frac);
        display_mat_background(mult, transform);
        display_mat_foreground_with_col(mat, transform, "i", "j", BLUE);
        display_mat_foreground(mult, transform, "i", "j");
        display_vec_with_col(mult * vec, transform, "", RED);
    }
    check.frames_finished()
}

fn interactive_mul(frame_data: FrameData) -> bool {
    let transform = frame_data.transform;
    let vecs = VECS.lock().unwrap();
    let mat = Mat2::new(vecs[0].x, vecs[1].x, vecs[0].y, vecs[1].y);
    let vec = vecs[2];

    display_background(transform);
    process_vec_change(frame_data.whiteboard, transform, vecs, false);

    transform.point_of_interest(vec2(-5.0, -5.0));
    transform.point_of_interest(vec2(5.0, 5.0));

    display_mat_background(mat, transform);
    display_mat_foreground(mat, transform, &format!("i: ({:.1}, {:.1})", mat.i().x, mat.i().y), &format!("j: ({:.1}, {:.1})", mat.j().x, mat.j().y));
    display_vec_with_col(mat * vec, transform, &format!("i: ({:.1}, {:.1})", (mat * vec).x, (mat * vec).y), RED);

    if frame_data.time > 0.0 {
        let mut vecs = VECS.lock().unwrap();
        vecs[0] = vecs[0].normalize();
        vecs[1] = vecs[0].perp();
    }

    frame_data.time > 0.0
}

fn select_angle(frame_data: FrameData) -> bool {
    let transform = frame_data.transform;

    let vecs = VECS.lock().unwrap();
    
    display_background(transform);
    transform.point_of_interest(vec2(-3.0, -3.0));
    transform.point_of_interest(vec2(3.0, 3.0));
    
    display_vec_with_col(vecs[0], transform, &format!("i: ({:.1}, {:.1})", vecs[0].x, vecs[0].y), GOLD);
    display_vec_with_col(vecs[1], transform, &format!("j: ({:.1}, {:.1})", vecs[1].x, vecs[1].y), GOLD);
    display_vec_with_col(vecs[2], transform, &format!("({:.1}, {:.1})", vecs[2].x, vecs[2].y), RED);

    process_rot_change(frame_data.whiteboard, transform, vecs, true);

    frame_data.time > 0.0
}


fn rot_mul(frame_data: FrameData) -> bool {
    let mut check = FrameCheck::new(frame_data.time);
    let transform = frame_data.transform;
    let vecs = VECS.lock().unwrap();
    let mat = Mat2::new(vecs[0].x, vecs[1].x, vecs[0].y, vecs[1].y);
    let vec = vecs[2];

    display_background(transform);
    if let Some(frac) = check.smooth_test(3.0) {
        let angle = vecs[0].to_angle() * frac;
        let i = Vec2::from_angle(angle);
        let j = i.perp();
        let mult = Mat2::new(i.x, j.x, i.y, j.y);
        display_mat_background(mult, transform);
        display_mat_foreground_with_col(mat, transform, "i", "j", BLUE);
        display_mat_foreground(mult, transform, "i", "j");
        display_vec_with_col(mult * vec, transform, "", RED);
    }
    check.frames_finished()
}

fn interactive_rot(frame_data: FrameData) -> bool {
    let transform = frame_data.transform;
    let vecs = VECS.lock().unwrap();
    let mat = Mat2::new(vecs[0].x, vecs[1].x, vecs[0].y, vecs[1].y);
    let vec = vecs[2];

    display_background(transform);
    
    let max = 3.0f32.max(vec.length().max(vecs[0].length().max(vecs[1].length())));
    transform.point_of_interest(vec2(-max, -max));
    transform.point_of_interest(vec2(max, max));
    
    display_mat_background(mat, transform);
    display_mat_foreground(mat, transform, &format!("i: ({:.1}, {:.1})", mat.i().x, mat.i().y), &format!("j: ({:.1}, {:.1})", mat.j().x, mat.j().y));
    display_vec_with_col(mat * vec, transform, &format!("i: ({:.1}, {:.1})", (mat * vec).x, (mat * vec).y), RED);
    
    process_rot_change(frame_data.whiteboard, transform, vecs, false);

    frame_data.time > 0.0
}

fn decomposition(frame_data: FrameData) -> bool {
    let transform = frame_data.transform;
    let mut check = FrameCheck::new(frame_data.time);
    let vecs = VECS.lock().unwrap();
    let mat = Mat2::new(vecs[0].x, vecs[1].x, vecs[0].y, vecs[1].y);

    display_background(transform);
    
    if let Some(frac) = check.smooth_test(3.0) {
        display_arc(vec2(0.0, 0.0), 0.3, 0.0, frac * vecs[0].to_angle(), RED, false, transform);
        display_arc(vec2(0.0, 0.0), 0.3, std::f32::consts::PI / 2.0, frac * vecs[0].to_angle(), RED, false, transform);
        display_line(frac * vec2(vecs[0].x, 0.0) + (1.0 - frac) * vecs[0], vecs[0], transform, "", BLUE);
        display_line(frac * vec2(0.0, vecs[1].y) + (1.0 - frac) * vecs[1], vecs[1], transform, "", BLUE);
        display_mat_background_with_col(mat, transform, lerp_colours(LIGHTGRAY, BLANK, frac), lerp_colours(GRAY, BLANK, frac));
    }
    display_mat_foreground(mat, transform, &format!("i: ({:.1}, {:.1})", mat.i().x, mat.i().y), &format!("j: ({:.1}, {:.1})", mat.j().x, mat.j().y));
    check.frames_finished()
}

fn static_decomposition(frame_data: FrameData) -> bool {
    let transform = frame_data.transform;
    let vecs = VECS.lock().unwrap();
    let mat = Mat2::new(vecs[0].x, vecs[1].x, vecs[0].y, vecs[1].y);
    
    display_background(transform);

    display_arc(vec2(0.0, 0.0), 0.3, 0.0, vecs[0].to_angle(), RED, false, transform);
    display_arc(vec2(0.0, 0.0), 0.3, std::f32::consts::PI / 2.0, vecs[0].to_angle(), RED, false, transform);
    display_line(vec2(0.0, vecs[1].y), vecs[1], transform, "", BLUE);
    display_line(vec2(vecs[0].x, 0.0), vecs[0], transform, "", BLUE);

    display_mat_foreground(mat, transform, &format!("i: ({:.1}, {:.1})", mat.i().x, mat.i().y), &format!("j: ({:.1}, {:.1})", mat.j().x, mat.j().y));

    process_rot_change(frame_data.whiteboard, transform, vecs, false);

    frame_data.time > 0.0
}