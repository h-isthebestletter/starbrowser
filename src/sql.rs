use crate::quaternion::*;
use crate::star::*;
use rusqlite::{Connection, Error, Result};
use std::path::Path;

const STAR_DIST_SCALE: f64 = 10000.0;

pub fn query_stars() -> Result<Vec<Result<Star, Error>>, Error> {
    let path = Path::new("db/hygstars.db");
    let conn = Connection::open(path)?;

    let mut stmt = conn.prepare(
        r#"
            SELECT x, y, z, mag, absmag, ci, proper FROM stars
            WHERE (
                proper <> 'Sol'
                OR proper IS NULL
            )
            AND x IS NOT NULL
            AND y IS NOT NULL
            AND z IS NOT NULL
            AND mag IS NOT NULL
            AND ci IS NOT NULL
            ORDER BY mag ASC
        "#,
    )?;
    let stars = stmt
        .query_map([], |star| {
            let x: f64 = star.get("x")?;
            let y: f64 = star.get("y")?;
            let z: f64 = star.get("z")?;
            Ok(Star {
                quat: Quaternion {
                    x: x * STAR_DIST_SCALE,
                    y: y * STAR_DIST_SCALE,
                    z: z * STAR_DIST_SCALE,
                    w: 0.,
                },
                mag: star.get("mag")?,
                absmag: star.get("absmag")?,
                color: bv_to_rgb(star.get("ci")?),
                name: star.get("proper")?,
            })
        })?
        .collect::<Vec<Result<Star, Error>>>();

    Ok(stars)
}

pub fn query_lines() -> Result<Vec<Result<Quaternion, Error>>, Error> {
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
    let points = stmt
        .query_map([], |point| {
            let x: f64 = point.get("x")?;
            let y: f64 = point.get("y")?;
            let z: f64 = point.get("z")?;
            Ok(Quaternion {
                x: x * STAR_DIST_SCALE,
                y: y * STAR_DIST_SCALE,
                z: z * STAR_DIST_SCALE,
                w: 0.,
            })
        })?
        .collect::<Vec<Result<Quaternion, Error>>>();

    println!("{}", points.len());
    Ok(points)
}
