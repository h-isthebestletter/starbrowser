use color::cons_shorthand_to_color;
use sdl2::event::Event;
use sdl2::gfx::primitives::DrawRenderer;
use sdl2::keyboard::Keycode;
use sdl2::mouse::MouseButton;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::{Canvas, TextureCreator, TextureQuery};
use sdl2::ttf::Font;
use sdl2::video::{Window, WindowContext};
use sdl2::EventPump;

use std::path::Path;
use std::time::Duration;

use rusqlite::Error;

use rayon::prelude::*;

mod quaternion;
use quaternion::*;

mod sql;
use sql::*;

mod star;
use star::Star;

mod line;
use line::*;

mod tests;

mod color;

fn transform_quat(
    quat: Quaternion,
    rot_quat: Quaternion,
    perspective: f64,
    shift: Quaternion,
) -> Quaternion {
    // println!("{:?}", shift);
    ((quat - shift) * 10000.0)
        .rotate_no_angle(rot_quat)
        .perspective(perspective)
    // .zoom(state.zoom)
}

fn transform_line(
    line: Line,
    rot_quat: Quaternion,
    perspective: f64,
    shift: Quaternion,
) -> (Quaternion, Quaternion) {
    (
        transform_quat(line.quat1, rot_quat, perspective, shift),
        transform_quat(line.quat2, rot_quat, perspective, shift),
    )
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

fn travel(state: &mut State, index: Option<usize>, pos: Option<Quaternion>) {
    // println!("{:?}", state.selected_stars); // debug

    // no index, provided pos => travels to pos
    // provided index, no pos => travels to star at index
    // no index, no pos => travels to first star in state.stars (the sun)

    // update star location
    if let Some(x) = pos {
        state.location = Location::Quaternion(x);
    } else {
        let selected;
        if let Some(x) = index {
            selected = state.stars[x].clone();
        } else if state.selected_stars.len() > 0 {
            selected = state.selected_stars[0].clone();
        } else {
            return;
        }
        // println!("{} {:?}", selected.id, selected.name); // debug
        state.location = Location::Star(selected);
    }

    // update star magnitude
    state.stars.par_iter_mut().for_each(|star| {
        let transformed_quat = star.quat - state.location.get_location();
        let distance = (transformed_quat.x * transformed_quat.x
            + transformed_quat.y * transformed_quat.y
            + transformed_quat.z * transformed_quat.z)
            .sqrt();
        star.mag = -5. + 5. * (distance.log10() as f32) + star.absmag;
    });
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

#[derive(Debug, Clone)]
enum Location {
    Star(Star),
    Quaternion(Quaternion),
}

impl Location {
    fn get_location(&self) -> Quaternion {
        match self {
            Location::Star(x) => x.quat.clone(),
            Location::Quaternion(y) => y.clone(),
        }
    }
}

struct State {
    // window size
    window_width: u32,
    window_height: u32,
    // data
    stars: Vec<Star>,
    lines: Vec<Line>,
    // user defined
    location: Location,
    selected_stars: Vec<Star>,
    selected_stars_names: Vec<String>,
    // user controlled
    rot_quat: Quaternion,
    perspective: f64,
    viewing_pyramid: ViewingPyramid,
    // user input
    current_keys: Vec<Keycode>,
    cursor_pos: CursorPos,
    // operation modes
    show_lines: bool,
    show_boundaries: bool,
    // other
    fps: u32,
}

impl Default for State {
    fn default() -> Self {
        let queried_stars = query_stars().unwrap();
        let sun = queried_stars[0].clone();
        let mut before_pyramid = Self {
            window_width: 800,
            window_height: 600,
            stars: queried_stars,
            selected_stars: vec![],
            selected_stars_names: vec![],
            lines: query_lines().unwrap(),
            location: Location::Star(sun),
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
            show_lines: true,
            show_boundaries: false,
            fps: 60,
        };
        recalculate_viewing_pyramid(&mut before_pyramid);
        before_pyramid // after recalculate_viewing_pyramid the view pyramid is set
    }
}

fn update(
    canvas: &mut Canvas<Window>,
    state: &mut State,
    event_pump: &mut EventPump,
) -> Result<(), String> {
    // Err(_) means the program should end, Ok(()) means it should continue
    // handle event
    // calculate drawing data
    let half_ww = state.window_width / 2;
    let half_wh = state.window_height / 2;
    let location = state.location.get_location();

    // calculate line drawing data
    'outer: for line in state.lines.iter_mut() {
        let mut trimmed_line = line.clone() - location;
        if trimmed_line.quat1.is_close_to_zero() {
            trimmed_line.quat1 =
                Quaternion::new(0., 0., -1., 0.).rotate_no_angle(state.rot_quat.conj());
        }
        if trimmed_line.quat2.is_close_to_zero() {
            trimmed_line.quat2 =
                Quaternion::new(0., 0., -1., 0.).rotate_no_angle(state.rot_quat.conj());
        }

        for normal in [
            state.viewing_pyramid.left,
            state.viewing_pyramid.right,
            state.viewing_pyramid.top,
            state.viewing_pyramid.bottom,
        ] {
            if let Some(x) = trimmed_line.line_trim(normal.rotate_no_angle(state.rot_quat.conj())) {
                trimmed_line = x;
            } else {
                (line.x1, line.y1, line.x2, line.y2) = (None, None, None, None);
                continue 'outer; // trimming returned None, the line is invisible so it is not drawn
            }
        }

        let transformed_line = transform_line(
            trimmed_line,
            state.rot_quat,
            state.perspective,
            Quaternion::new(0., 0., 0., 0.),
        );

        line.transformed_quat1 = transformed_line.0;
        line.transformed_quat2 = transformed_line.1;
        line.x1 = Some(transformed_line.0.x as i16 + half_ww as i16);
        line.y1 = Some(-transformed_line.0.y as i16 + half_wh as i16);
        line.x2 = Some(transformed_line.1.x as i16 + half_ww as i16);
        line.y2 = Some(-transformed_line.1.y as i16 + half_wh as i16);
    }

    // calculate star drawing data
    state.stars.par_iter_mut().for_each(|star| {
        star.x = None;
        star.y = None;
        star.radius = None;
        if state
            .viewing_pyramid
            .rotate(state.rot_quat.conj())
            .quat_in_pyramid(star.quat - location)
        {
            let transformed =
                transform_quat(star.quat, state.rot_quat, state.perspective, location);

            star.transformed_quat = transformed;
            if let Location::Star(x) = state.location.clone() {
                if star.id == x.id as u32 {
                    return;
                }
            }

            let star_2d_x = transformed.x as i16 + half_ww as i16;
            let star_2d_y = -transformed.y as i16 + half_wh as i16;
            let star_2d_radius = star.radius_from_mag() as i16;
            star.x = Some(star_2d_x);
            star.y = Some(star_2d_y);
            star.radius = Some(star_2d_radius);
        }
    });

    for star in state.stars.iter() {
        if let (Some(x), Some(y), Some(r)) = (star.x, star.y, star.radius) {
            if (state.cursor_pos.x as i16 - x).abs() < r
                && (state.cursor_pos.y as i16 - y).abs() < r
            {
                state.selected_stars.push(star.clone());
                state.selected_stars_names.push(star.name.clone());
            }
        }
    }

    // handle events
    for event in event_pump.poll_iter() {
        match event {
            Event::Quit { .. } => {
                return Err(String::from("User exit program"));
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
                    // one-off key events
                    Keycode::F11 => {
                        canvas
                            .window_mut()
                            .set_fullscreen(sdl2::video::FullscreenType::Desktop)?;
                        state.window_width = canvas.window().display_mode()?.w as u32;
                        state.window_height = canvas.window().display_mode()?.h as u32;
                        recalculate_viewing_pyramid(state);
                    }
                    Keycode::Home => {
                        travel(state, Some(0), None);
                    }
                    Keycode::Slash => {
                        state.show_lines = !state.show_lines;
                    }
                    Keycode::C => {
                        state.show_boundaries = !state.show_boundaries;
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
            Event::MouseButtonDown {
                mouse_btn: MouseButton::Left,
                ..
            } => {
                travel(state, None, None);
            }
            _ => {}
        }
    }

    let inverse_rot_quat = state.rot_quat.inv();
    let current_x = inverse_rot_quat * Quaternion::new(1., 0., 0., 0.) * inverse_rot_quat.conj();
    let current_y = inverse_rot_quat * Quaternion::new(0., 1., 0., 0.) * inverse_rot_quat.conj();
    let current_z = inverse_rot_quat * Quaternion::new(0., 0., 1., 0.) * inverse_rot_quat.conj();
    for key in state.current_keys.clone().iter() {
        match key {
            // repeating key events
            &Keycode::W => {
                state.rot_quat =
                    state.rot_quat * current_x.encode_rotation(20. / state.perspective);
            }
            &Keycode::S => {
                state.rot_quat =
                    state.rot_quat * current_x.encode_rotation(-20. / state.perspective);
            }
            &Keycode::A => {
                state.rot_quat =
                    state.rot_quat * current_y.encode_rotation(20. / state.perspective);
            }
            &Keycode::D => {
                state.rot_quat =
                    state.rot_quat * current_y.encode_rotation(-20. / state.perspective);
            }
            &Keycode::Q => {
                state.rot_quat =
                    state.rot_quat * current_z.encode_rotation(25. / state.perspective);
            }
            &Keycode::E => {
                state.rot_quat =
                    state.rot_quat * current_z.encode_rotation(-25. / state.perspective);
            }
            &Keycode::Comma => {
                state.perspective = (state.perspective * 0.9765625).max(10.);
                recalculate_viewing_pyramid(state);
            }
            &Keycode::Period => {
                state.perspective *= 1.024;
                recalculate_viewing_pyramid(state);
            }
            &Keycode::PageUp => {
                let new_location = state.location.clone().get_location()
                    + Quaternion::new(0., -1., 0., 1.).rotate_no_angle(state.rot_quat.conj());
                travel(state, None, Some(new_location));
            }
            &Keycode::PageDown => {
                let new_location = state.location.clone().get_location()
                    + Quaternion::new(0., 1., 0., 1.).rotate_no_angle(state.rot_quat.conj());
                travel(state, None, Some(new_location));
            }
            &Keycode::Left => {
                let new_location = state.location.clone().get_location()
                    + Quaternion::new(1., 0., 0., 1.).rotate_no_angle(state.rot_quat.conj());
                travel(state, None, Some(new_location));
            }
            &Keycode::Right => {
                let new_location = state.location.clone().get_location()
                    + Quaternion::new(-1., 0., 0., 1.).rotate_no_angle(state.rot_quat.conj());
                travel(state, None, Some(new_location));
            }
            &Keycode::Up => {
                let new_location = state.location.clone().get_location()
                    + Quaternion::new(0., 0., -1., 1.).rotate_no_angle(state.rot_quat.conj());
                travel(state, None, Some(new_location));
            }
            &Keycode::Down => {
                let new_location = state.location.clone().get_location()
                    + Quaternion::new(0., 0., 1., 1.).rotate_no_angle(state.rot_quat.conj());
                travel(state, None, Some(new_location));
            }
            _ => {}
        }
    }

    Ok(())
}

fn render_text(
    font: &Font,
    canvas: &mut Canvas<Window>,
    texture_creator: &TextureCreator<WindowContext>,
    state: &State,
    text: String,
    dest_x: i32,
    dest_y: i32,
    padding: u32,
) -> Result<(), String> {
    let text_surface = font
        .render(&text)
        .blended(Color::WHITE)
        .map_err(|_| String::from("Failed to draw font"))?
        .as_texture(texture_creator)
        .map_err(|_| String::from("Error convering to texture"))?;

    let TextureQuery {
        width: x,
        height: y,
        ..
    } = text_surface.query();
    canvas.copy(
        &text_surface,
        // src
        Rect::new(
            0,
            0,
            x.min(state.window_width - padding * 2),
            y.min(state.window_height - padding * 2),
        ),
        // dest
        Rect::new(
            dest_x + padding as i32,
            dest_y + padding as i32,
            x.min(state.window_width - padding),
            y.min(state.window_height - padding),
        ),
    )?;
    Ok(())
}

fn render(
    canvas: &mut Canvas<Window>,
    state: &State,
    font: &Font,
    texture_creator: &TextureCreator<WindowContext>,
) -> Result<(), String> {
    canvas.set_draw_color(Color::BLACK);
    canvas.clear();
    // canvas.set_draw_color(WHITE);

    let mut canvas_texture = texture_creator
        .create_texture_target(
            texture_creator.default_pixel_format(),
            state.window_width,
            state.window_height,
        )
        .unwrap();

    // println!("{} {}", state.window_width, state.window_height);

    // make a little square texture and make it white
    let mut rect_texture = texture_creator
        .create_texture_target(texture_creator.default_pixel_format(), 2, 2)
        .unwrap();
    // rect_texture.set_blend_mode(sdl2::render::BlendMode::None);
    canvas
        .with_texture_canvas(&mut rect_texture, |texture| {
            texture.set_draw_color(Color::WHITE);
            texture.clear();
        })
        .unwrap();

    canvas
        .with_texture_canvas(&mut canvas_texture, |texture| {
            texture.set_draw_color(Color::BLACK);
            texture.clear();
            // canvas.set_draw_color(WHITE);
            for star in state.stars.iter() {
                if let (Some(x), Some(y), Some(r)) = (star.x, star.y, star.radius) {
                    if r == 1 {
                        // small stars
                        if !state.show_boundaries {
                            rect_texture.set_color_mod(star.color.r, star.color.g, star.color.b);
                        } else {
                            if let Some(c) = star.con.clone() {
                                let cons_color: Color = cons_shorthand_to_color(&c).into();
                                rect_texture.set_color_mod(
                                    cons_color.r,
                                    cons_color.g,
                                    cons_color.b,
                                );
                            } else {
                                rect_texture.set_color_mod(255, 255, 255);
                            }
                        }
                        texture
                            .copy(
                                &rect_texture,
                                None,
                                Rect::new((x - 1).into(), (y - 1).into(), 2, 2),
                            )
                            .unwrap();
                    } else {
                        // big stars
                        if !state.show_boundaries {
                            texture.filled_circle(x, y, r, star.color).unwrap();
                        } else {
                            if let Some(c) = star.con.clone() {
                                let cons_color: Color = cons_shorthand_to_color(&c).into();
                                texture.filled_circle(x, y, r, cons_color).unwrap();
                            } else {
                                texture.filled_circle(x, y, r, Color::WHITE).unwrap();
                            }
                        }
                    }
                }
            }
        })
        .map_err(|_| String::from("Failed to draw stars"))?;

    canvas.copy(&canvas_texture, None, None)?;

    if state.show_lines {
        for line in state.lines.iter() {
            if let (Some(x1), Some(y1), Some(x2), Some(y2)) = (line.x1, line.y1, line.x2, line.y2) {
                canvas.line(x1, y1, x2, y2, Color::WHITE)?;
            }
        }
    }

    let location_name;
    if let Location::Star(x) = state.location.clone() {
        location_name = x.name;
    } else {
        location_name = String::from("somewhere in space");
    }

    render_text(
        &font,
        canvas,
        &texture_creator,
        &state,
        format!(
            "At: {}, hovering over {:?}",
            location_name, state.selected_stars_names
        ),
        0,
        0,
        10,
    )?;

    render_text(
        &font,
        canvas,
        &texture_creator,
        &state,
        format!("FPS: {}", state.fps),
        0,
        state.window_height as i32 - 30,
        10,
    )?;
    // canvas.string(10, 10, Color::RGB(255, 255, 255))?;

    canvas.present();
    Ok(())
}

fn main() -> Result<(), String> {
    let mut fps_manager = sdl2::gfx::framerate::FPSManager::new();
    fps_manager.set_framerate(60)?;
    let mut state = State::default();
    recalculate_viewing_pyramid(&mut state);
    travel(&mut state, Some(0), None);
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
    let font = font_context.load_font(Path::new("font/juliamono/JuliaMono-Regular.ttf"), 18)?;

    let mut event_pump = sdl_context.event_pump()?;

    // main loop
    'running: loop {
        // handle events
        match update(&mut canvas, &mut state, &mut event_pump) {
            Err(e) => {
                println!("{:?}", e);
                break 'running;
            }
            _ => {}
        }
        // draw
        render(&mut canvas, &mut state, &font, &texture_creator)?;
        // reset selected stars
        state.selected_stars.clear();
        state.selected_stars_names.clear();
        // state.current_keys.clear();
        state.fps = (1000.0 / fps_manager.delay() as f32) as u32;
    }

    Ok(())
}
