use crate::line::*;
use crate::quaternion::*;
use crate::star::*;
use rusqlite::{Connection, Error, Result};
use std::path::Path;

fn format_name(
    proper: Option<String>,
    hd: Option<u32>,
    bayer: Option<String>,
    flamsteed: Option<u16>,
    con: Option<String>,
) -> String {
    match (proper, hd, bayer, flamsteed, con) {
        (Some(p), _, _, _, _) => format!("{}", p),
        (None, _, Some(b), Some(f), Some(c)) => format!("{}{} {}", f, b, c),
        (None, _, Some(b), None, Some(c)) => format!("{} {}", b, c),
        (None, _, None, Some(f), Some(c)) => format!("{} {}", f, c),
        (None, Some(h), None, None, _) => format!("HD {}", h),
        _ => String::from("No name"),
    }
}

pub fn query_stars<'a>() -> Result<Vec<Star>, Error> {
    let path = Path::new("db/hygstars.db");
    let conn = Connection::open(path)?;

    let mut stmt = conn.prepare(
        r#"
            SELECT id, hd, x, y, z, absmag, ci, proper, bayer, flam, con FROM stars
            WHERE x IS NOT NULL
            AND y IS NOT NULL
            AND z IS NOT NULL
            AND absmag IS NOT NULL
            AND ci IS NOT NULL
            ORDER BY id ASC
        "#,
    )?;
    let mut stars = stmt.query([])?;
    let mut ret = vec![];
    // id is not the database's id!!
    // this is because there is NO GUARANTEE that the ids in the database are contiguous,
    // but we need it to be.
    let mut id = 0;

    while let Ok(Some(star)) = stars.next() {
        let hd: Result<Option<u32>, Error> = star.get("hd");
        let x: Result<f64, Error> = star.get("x");
        let y: Result<f64, Error> = star.get("y");
        let z: Result<f64, Error> = star.get("z");
        let absmag = star.get("absmag");
        let ci = star.get("ci");
        let proper: Result<Option<String>, Error> = star.get("proper");
        let bayer: Result<Option<String>, Error> = star.get("bayer");
        let flam: Result<Option<u16>, Error> = star.get("flam");
        let con: Result<Option<String>, Error> = star.get("con");
        if let (
            Ok(x),
            Ok(y),
            Ok(z),
            Ok(absmag),
            Ok(ci),
            Ok(proper),
            Ok(hd),
            Ok(bayer),
            Ok(flam),
            Ok(con),
        ) = (x, y, z, absmag, ci, proper, hd, bayer, flam, con)
        {
            let quat = Quaternion { x, y, z, w: 0. };
            let name = format_name(proper, hd, bayer, flam, con.clone());
            let ref_star = Star {
                id,
                quat,
                transformed_quat: quat * 10000.0,
                mag: 0.,
                absmag,
                color: bv_to_rgb(ci),
                name,
                con,
                // render data cache
                x: Some(0),
                y: Some(0),
                radius: Some(0),
            };
            ret.push(ref_star);
        } else {
            panic!("SQL error");
        }
        id += 1;
    }

    Ok(ret)
}

pub fn query_lines() -> Result<Vec<Line>, Error> {
    let path = Path::new("db/hygstars.db");
    let conn = Connection::open(path)?;

    let mut stmt = conn.prepare(
        r#"
            SELECT s.x, s.y, s.z
            FROM lines l
            JOIN stars s
            ON l.hip = s.hip
            ORDER BY l.id
        "#,
    )?;
    let mut points = stmt.query([])?;
    let mut ret = vec![];
    let mut i = 0usize;
    let mut first_point = Quaternion::new(0., 0., 0., 0.);
    while let Ok(Some(point)) = points.next() {
        let x: Result<f64, Error> = point.get("x");
        let y: Result<f64, Error> = point.get("y");
        let z: Result<f64, Error> = point.get("z");

        if let (Ok(x), Ok(y), Ok(z)) = (x, y, z) {
            if i & 1 == 0 {
                // even index
                first_point = Quaternion { x, y, z, w: 0. };
            } else {
                // odd index
                ret.push(Line::new(first_point, Quaternion { x, y, z, w: 0. }));
            }
        } else {
            panic!("SQL error");
        }

        i += 1;
    }

    // println!("{}", points.len());
    Ok(ret)
}
