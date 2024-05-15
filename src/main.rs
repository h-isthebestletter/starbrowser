use sdl2::event::Event;
use sdl2::gfx::primitives::DrawRenderer;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::{Canvas, TextureCreator, TextureQuery};
use sdl2::video::{Window, WindowContext};
// use sdl2::render::WindowCanvas;
use sdl2::ttf::Font;

use std::path::Path;
use std::time::Duration;

use rusqlite::Error;

mod quaternion;
use quaternion::*;

mod sql;
use sql::*;

mod star;
use star::Star;

mod tests;

fn transform_quat(quat: Quaternion, state: &State) -> Quaternion {
    quat.rotate_no_angle(state.rot_quat)
        .perspective(state.perspective)
    // .zoom(state.zoom)
}

fn recalculate_viewing_pyramid(state: &mut State) {
    let horizontal_fov = 2. * ((state.window_width as f64 / 2.) / state.perspective).atan();
    let vertical_fov = 2. * ((state.window_height as f64 / 2.) / state.perspective).atan();

    // viewing pyramid's sides
    let left = Quaternion::new(
        (horizontal_fov / 2.).cos(),
        0.0,
        -(horizontal_fov / 2.).sin(),
        1.0,
    );
    let right = Quaternion::new(
        -(horizontal_fov / 2.).cos(),
        0.0,
        -(horizontal_fov / 2.).sin(),
        1.0,
    );
    let top = Quaternion::new(
        0.0,
        -(vertical_fov / 2.).cos(),
        -(vertical_fov / 2.).sin(),
        1.0,
    );
    let bottom = Quaternion::new(
        0.0,
        (vertical_fov / 2.).cos(),
        -(vertical_fov / 2.).sin(),
        1.0,
    );
    state.viewing_pyramid = ViewingPyramid {
        left,
        right,
        top,
        bottom,
    };
}

#[derive(Debug, Copy, Clone)]
struct ViewingPyramid {
    left: Quaternion,
    right: Quaternion,
    top: Quaternion,
    bottom: Quaternion,
}

impl ViewingPyramid {
    fn quat_in_pyramid(&self, quat: Quaternion) -> bool {
        let left_test = which_side_of_plane(&quat, &self.left);
        let right_test = which_side_of_plane(&quat, &self.right);
        let top_test = which_side_of_plane(&quat, &self.top);
        let bottom_test = which_side_of_plane(&quat, &self.bottom);
        return left_test && right_test && top_test && bottom_test;
    }

    fn rotate(self, rot_quat: Quaternion) -> Self {
        ViewingPyramid {
            left: self.left.rotate_no_angle(rot_quat),
            right: self.right.rotate_no_angle(rot_quat),
            top: self.top.rotate_no_angle(rot_quat),
            bottom: self.bottom.rotate_no_angle(rot_quat),
        }
    }
}

struct CursorPos {
    x: i32,
    y: i32,
}

struct State {
    window_width: u32,
    window_height: u32,
    stars: Vec<Result<Star, Error>>,
    lines: Vec<Result<Quaternion, Error>>,
    rot_quat: Quaternion,
    perspective: f64,
    viewing_pyramid: ViewingPyramid,
    current_keys: Vec<Keycode>,
    cursor_pos: CursorPos,
}

impl Default for State {
    fn default() -> Self {
        let mut before_pyramid = Self {
            window_width: 800,
            window_height: 600,
            stars: query_stars().unwrap(),
            lines: query_lines().unwrap(),
            rot_quat: Quaternion::new(0., 0., 0., 1.),
            viewing_pyramid: ViewingPyramid {
                left: Quaternion::new(0., 0., 0., 1.),
                right: Quaternion::new(0., 0., 0., 1.),
                top: Quaternion::new(0., 0., 0., 1.),
                bottom: Quaternion::new(0., 0., 0., 1.),
            },
            perspective: 500.0,
            current_keys: vec![],
            cursor_pos: CursorPos { x: 0, y: 0 },
        };
        recalculate_viewing_pyramid(&mut before_pyramid);
        before_pyramid // after recalculate_viewing_pyramid the view pyramid is set
    }
}

fn render(
    canvas: &mut Canvas<Window>,
    state: &State,
    font: &Font,
    texture_creator: &TextureCreator<WindowContext>,
) -> Result<(), String> {
    canvas.set_draw_color(Color::RGB(0, 0, 0));
    canvas.clear();
    let half_ww = state.window_width / 2;
    let half_wh = state.window_height / 2;

    'outer: for line in state.lines.chunks(2) {
        let (p0, p1) = (
            line[0].as_ref().clone().unwrap(),
            line[1].as_ref().clone().unwrap(),
        );

        let (mut trimmed_p0, mut trimmed_p1) = (p0.clone(), p1.clone());

        for normal in [
            state.viewing_pyramid.left,
            state.viewing_pyramid.right,
            state.viewing_pyramid.top,
            state.viewing_pyramid.bottom,
        ] {
            if let Some((a, b)) = line_trim(
                trimmed_p0,
                trimmed_p1,
                normal.rotate_no_angle(state.rot_quat.conj()),
            ) {
                trimmed_p0 = a;
                trimmed_p1 = b;
            } else {
                continue 'outer; // trimming returned None, the line is invisible so it is not drawn
            }
        }

        let transformed_p0 = transform_quat(trimmed_p0, state);
        let transformed_p1 = transform_quat(trimmed_p1, state);

        canvas.line(
            transformed_p0.x as i16 + half_ww as i16,
            -transformed_p0.y as i16 + half_wh as i16,
            transformed_p1.x as i16 + half_ww as i16,
            -transformed_p1.y as i16 + half_wh as i16,
            Color::RGB(255, 255, 255),
        )?;
    }

    let mut selected_stars: Vec<&str> = vec![];

    for star in state.stars.iter() {
        let star = star.as_ref().clone().unwrap();

        if state
            .viewing_pyramid
            .rotate(state.rot_quat.conj())
            .quat_in_pyramid(star.quat)
        {
            let transformed = transform_quat(star.quat, state);
            let star_2d_x = transformed.x as i16 + half_ww as i16;
            let star_2d_y = -transformed.y as i16 + half_wh as i16;
            let star_2d_radius = star.radius_from_mag() as i16;
            canvas.filled_circle(star_2d_x, star_2d_y, star_2d_radius, star.color)?;

            if (state.cursor_pos.x as i16 - star_2d_x).abs() < star_2d_radius
                && (state.cursor_pos.y as i16 - star_2d_y).abs() < star_2d_radius
            {
                if let Some(name) = star.name.as_ref() {
                    selected_stars.push(name);
                }
            }
        }
    }

    // what the hell do i do with this???
    let text_surface = font
        .render(&format!("{:?}", selected_stars))
        .solid(Color::RGB(255, 255, 255))
        .map_err(|_| String::from("Failed to draw font"))?
        .as_texture(texture_creator)
        .map_err(|_| String::from("Error convering to texture"))?;

    let TextureQuery {
        width: x,
        height: y,
        ..
    } = text_surface.query();
    canvas.copy(&text_surface, None, Rect::new(10, 10, x, y))?;

    // canvas.string(10, 10, Color::RGB(255, 255, 255))?;

    canvas.present();
    Ok(())
}

fn main() -> Result<(), String> {
    let mut state = State::default();
    recalculate_viewing_pyramid(&mut state);
    println!("{:?}", state.viewing_pyramid);
    let sdl_context = sdl2::init()?;
    let video_subsystem = sdl_context.video()?;

    let window = video_subsystem
        .window("test", state.window_width, state.window_height)
        .position_centered()
        .build()
        .expect("could not initialize video subsystem");

    let mut canvas = window
        .into_canvas()
        .build()
        .expect("could not make a canvas");

    let texture_creator = canvas.texture_creator();

    let font_context = sdl2::ttf::init().map_err(|_| String::from("Font library init error"))?;
    let font = font_context.load_font(Path::new("font/juliamono/JuliaMono-Regular.ttf"), 24)?;

    let mut event_pump = sdl_context.event_pump()?;

    // main loop
    'running: loop {
        // handle events
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. } => {
                    break 'running;
                }
                Event::MouseMotion { x, y, .. } => {
                    state.cursor_pos.x = x;
                    state.cursor_pos.y = y;
                }
                Event::KeyDown {
                    keycode: Some(key),
                    repeat: false,
                    ..
                } => {
                    match key {
                        Keycode::F11 => {
                            canvas
                                .window_mut()
                                .set_fullscreen(sdl2::video::FullscreenType::Desktop)?;
                            state.window_width = canvas.window().display_mode()?.w as u32;
                            state.window_height = canvas.window().display_mode()?.h as u32;
                            recalculate_viewing_pyramid(&mut state);
                        }
                        _ => {
                            state.current_keys.push(key);
                        }
                    };
                }
                Event::KeyUp {
                    keycode: Some(key), ..
                } => {
                    state.current_keys.retain(|x| x != &key);
                }
                _ => {}
            }
        }

        let inverse_rot_quat = state.rot_quat.inv();
        let current_x =
            inverse_rot_quat * Quaternion::new(1., 0., 0., 0.) * inverse_rot_quat.conj();
        let current_y =
            inverse_rot_quat * Quaternion::new(0., 1., 0., 0.) * inverse_rot_quat.conj();
        let current_z =
            inverse_rot_quat * Quaternion::new(0., 0., 1., 0.) * inverse_rot_quat.conj();
        for key in state.current_keys.clone().iter() {
            match key {
                &Keycode::Up => {
                    state.rot_quat =
                        state.rot_quat * current_x.encode_rotation(20. / state.perspective);
                }
                &Keycode::Down => {
                    state.rot_quat =
                        state.rot_quat * current_x.encode_rotation(-20. / state.perspective);
                }
                &Keycode::Left => {
                    state.rot_quat =
                        state.rot_quat * current_y.encode_rotation(20. / state.perspective);
                }
                &Keycode::Right => {
                    state.rot_quat =
                        state.rot_quat * current_y.encode_rotation(-20. / state.perspective);
                }
                &Keycode::PageUp => {
                    state.rot_quat =
                        state.rot_quat * current_z.encode_rotation(25. / state.perspective);
                }
                &Keycode::PageDown => {
                    state.rot_quat =
                        state.rot_quat * current_z.encode_rotation(-25. / state.perspective);
                }
                &Keycode::Comma => {
                    state.perspective = (state.perspective * 0.9765625).max(10.);
                    recalculate_viewing_pyramid(&mut state);
                }
                &Keycode::Period => {
                    state.perspective *= 1.024;
                    recalculate_viewing_pyramid(&mut state);
                }
                _ => {}
            }
        }

        // draw
        render(&mut canvas, &state, &font, &texture_creator)?;

        // state.current_keys.clear();
        ::std::thread::sleep(Duration::new(0, 1_000_000_000u32 / 60));
    }

    Ok(())
}
