//! Test dispatch only; no formula or reference values.
use ps::uncertain::{Fields, Measured, Propagated, Uncertain, UncertainError};
use ricemath_plates_shells::{self as ps, Edge, Float, Plate};
pub(crate) type Records<T> = Vec<(Uncertain<T>, Vec<T>)>;
pub(crate) type AnyError = Box<dyn core::error::Error>;
pub(crate) fn records<T: Float, const N: usize, const M: usize>(
    f: Fields<T, N, M>,
) -> Result<Records<T>, AnyError> {
    f.fields
        .into_iter()
        .map(|v| {
            let Propagated { output, gradient } = v?;
            Ok((output, gradient.to_vec()))
        })
        .collect()
}
pub(crate) fn propagate<T: Float>(
    name: &str,
    edge: Edge,
    x: &[T],
    u: &[T],
) -> Result<Records<T>, AnyError> {
    match name {
        "circular_uniform" => records(ps::circular::circular_uniform_propagate(
            edge,
            x.try_into()?,
            u.try_into()?,
            None,
        )?),
        "circular_point" => records(ps::circular_load::circular_point_propagate(
            edge,
            x.try_into()?,
            u.try_into()?,
            None,
        )?),
        "circular_patch" => records(ps::circular_load::circular_patch_propagate(
            edge,
            x.try_into()?,
            u.try_into()?,
            None,
        )?),
        "annular_uniform" => records(ps::annular::annular_uniform_propagate(
            edge,
            x.try_into()?,
            u.try_into()?,
            None,
        )?),
        "annular_inner_load" => records(ps::annular::annular_inner_load_propagate(
            edge,
            x.try_into()?,
            u.try_into()?,
            None,
        )?),
        "sphere_pressure" => records(ps::membrane::sphere_pressure_propagate(
            x.try_into()?,
            u.try_into()?,
            None,
        )?),
        "cylinder_pressure" => records(ps::membrane::cylinder_pressure_propagate(
            x.try_into()?,
            u.try_into()?,
            None,
        )?),
        "cone_pressure" => records(ps::membrane::cone_pressure_propagate(
            x.try_into()?,
            u.try_into()?,
            None,
        )?),
        "ellipsoid_pressure" => records(ps::membrane::ellipsoid_pressure_propagate(
            x.try_into()?,
            u.try_into()?,
            None,
        )?),
        "torus_pressure" => records(ps::membrane::torus_pressure_propagate(
            x.try_into()?,
            u.try_into()?,
            None,
        )?),
        "spherical_dome_weight" => records(ps::dome::spherical_dome_weight_propagate(
            x.try_into()?,
            u.try_into()?,
            None,
        )?),
        "spherical_dome_snow" => records(ps::dome::spherical_dome_snow_propagate(
            x.try_into()?,
            u.try_into()?,
            None,
        )?),
        "conical_roof_weight" => records(ps::dome::conical_roof_weight_propagate(
            x.try_into()?,
            u.try_into()?,
            None,
        )?),
        "plate" => {
            let p = Plate::new_propagate(x.try_into()?, u.try_into()?, None)?;
            Ok(vec![(p.output, p.gradient.to_vec())])
        }
        _ => Err("unknown function".into()),
    }
}
pub(crate) fn plain<T: Float>(name: &str, edge: Edge, x: &[T]) -> Result<Vec<T>, AnyError> {
    match name {
        "circular_uniform" => {
            let [e, h, nu, a, q, r]: [T; 6] = x.try_into()?;
            Ok(ps::circular::circular_uniform(&Plate::new(e, h, nu)?, edge, a, q, r)?.to_vec())
        }
        "circular_point" => {
            let [e, h, nu, a, p, r]: [T; 6] = x.try_into()?;
            Ok(ps::circular_load::circular_point(&Plate::new(e, h, nu)?, edge, a, p, r)?.to_vec())
        }
        "circular_patch" => {
            let [e, h, nu, a, q, c, r]: [T; 7] = x.try_into()?;
            Ok(
                ps::circular_load::circular_patch(&Plate::new(e, h, nu)?, edge, a, q, c, r)?
                    .to_vec(),
            )
        }
        "annular_uniform" => {
            let [e, h, nu, a, b, q, r]: [T; 7] = x.try_into()?;
            Ok(ps::annular::annular_uniform(&Plate::new(e, h, nu)?, edge, a, b, q, r)?.to_vec())
        }
        "annular_inner_load" => {
            let [e, h, nu, a, b, p, r]: [T; 7] = x.try_into()?;
            Ok(ps::annular::annular_inner_load(&Plate::new(e, h, nu)?, edge, a, b, p, r)?.to_vec())
        }
        "sphere_pressure" => {
            let [p, radius]: [T; 2] = x.try_into()?;
            Ok(ps::membrane::sphere_pressure(p, radius)?.to_vec())
        }
        "cylinder_pressure" => {
            let [p, radius]: [T; 2] = x.try_into()?;
            Ok(ps::membrane::cylinder_pressure(p, radius)?.to_vec())
        }
        "cone_pressure" => {
            let [p, alpha, r0]: [T; 3] = x.try_into()?;
            Ok(ps::membrane::cone_pressure(p, alpha, r0)?.to_vec())
        }
        "ellipsoid_pressure" => {
            let [p, a, b, phi]: [T; 4] = x.try_into()?;
            Ok(ps::membrane::ellipsoid_pressure(p, a, b, phi)?.to_vec())
        }
        "torus_pressure" => {
            let [p, a, r0, phi]: [T; 4] = x.try_into()?;
            Ok(ps::membrane::torus_pressure(p, a, r0, phi)?.to_vec())
        }
        "spherical_dome_weight" => {
            let [g, radius, phi]: [T; 3] = x.try_into()?;
            Ok(ps::dome::spherical_dome_weight(g, radius, phi)?.to_vec())
        }
        "spherical_dome_snow" => {
            let [s, radius, phi]: [T; 3] = x.try_into()?;
            Ok(ps::dome::spherical_dome_snow(s, radius, phi)?.to_vec())
        }
        "conical_roof_weight" => {
            let [g, alpha, s]: [T; 3] = x.try_into()?;
            Ok(ps::dome::conical_roof_weight(g, alpha, s)?.to_vec())
        }
        "plate" => {
            let [e, h, nu]: [T; 3] = x.try_into()?;
            Ok(vec![Plate::new(e, h, nu)?.d])
        }
        _ => Err("unknown function".into()),
    }
}
pub(crate) fn upper<T: Float>(
    name: &str,
    edge: Edge,
    x: &[T],
    u: &[T],
) -> Result<Vec<Uncertain<T>>, AnyError> {
    let measured: Vec<_> = x
        .iter()
        .zip(u)
        .map(|(&v, &s)| Measured::new(v, s).map_err(UncertainError::from))
        .collect::<Result<_, UncertainError>>()?;
    match name {
        "circular_uniform" => {
            let [e, h, nu, a, q, r]: [Measured<T>; 6] = measured.as_slice().try_into()?;
            let f = ps::circular::circular_uniform_u(&Plate::new_u(e, h, nu)?, edge, a, q, r)?;
            Ok(vec![f.w?, f.slope?, f.mr?, f.mt?, f.qr?])
        }
        "circular_point" => {
            let [e, h, nu, a, p, r]: [Measured<T>; 6] = measured.as_slice().try_into()?;
            let f = ps::circular_load::circular_point_u(&Plate::new_u(e, h, nu)?, edge, a, p, r)?;
            Ok(vec![f.w?, f.slope?, f.mr?, f.mt?, f.qr?])
        }
        "circular_patch" => {
            let [e, h, nu, a, q, c, r]: [Measured<T>; 7] = measured.as_slice().try_into()?;
            let f =
                ps::circular_load::circular_patch_u(&Plate::new_u(e, h, nu)?, edge, a, q, c, r)?;
            Ok(vec![f.w?, f.slope?, f.mr?, f.mt?, f.qr?])
        }
        "annular_uniform" => {
            let [e, h, nu, a, b, q, r]: [Measured<T>; 7] = measured.as_slice().try_into()?;
            let f = ps::annular::annular_uniform_u(&Plate::new_u(e, h, nu)?, edge, a, b, q, r)?;
            Ok(vec![f.w?, f.slope?, f.mr?, f.mt?, f.qr?])
        }
        "annular_inner_load" => {
            let [e, h, nu, a, b, p, r]: [Measured<T>; 7] = measured.as_slice().try_into()?;
            let f = ps::annular::annular_inner_load_u(&Plate::new_u(e, h, nu)?, edge, a, b, p, r)?;
            Ok(vec![f.w?, f.slope?, f.mr?, f.mt?, f.qr?])
        }
        "sphere_pressure" => {
            let [p, radius]: [Measured<T>; 2] = measured.as_slice().try_into()?;
            let f = ps::membrane::sphere_pressure_u(p, radius)?;
            Ok(vec![f.n_meridian?, f.n_hoop?])
        }
        "cylinder_pressure" => {
            let [p, radius]: [Measured<T>; 2] = measured.as_slice().try_into()?;
            let f = ps::membrane::cylinder_pressure_u(p, radius)?;
            Ok(vec![f.n_meridian?, f.n_hoop?])
        }
        "cone_pressure" => {
            let [p, alpha, r0]: [Measured<T>; 3] = measured.as_slice().try_into()?;
            let f = ps::membrane::cone_pressure_u(p, alpha, r0)?;
            Ok(vec![f.n_meridian?, f.n_hoop?])
        }
        "ellipsoid_pressure" => {
            let [p, a, b, phi]: [Measured<T>; 4] = measured.as_slice().try_into()?;
            let f = ps::membrane::ellipsoid_pressure_u(p, a, b, phi)?;
            Ok(vec![f.n_meridian?, f.n_hoop?])
        }
        "torus_pressure" => {
            let [p, a, r0, phi]: [Measured<T>; 4] = measured.as_slice().try_into()?;
            let f = ps::membrane::torus_pressure_u(p, a, r0, phi)?;
            Ok(vec![f.n_meridian?, f.n_hoop?])
        }
        "spherical_dome_weight" => {
            let [g, radius, phi]: [Measured<T>; 3] = measured.as_slice().try_into()?;
            let f = ps::dome::spherical_dome_weight_u(g, radius, phi)?;
            Ok(vec![f.n_meridian?, f.n_hoop?])
        }
        "spherical_dome_snow" => {
            let [s, radius, phi]: [Measured<T>; 3] = measured.as_slice().try_into()?;
            let f = ps::dome::spherical_dome_snow_u(s, radius, phi)?;
            Ok(vec![f.n_meridian?, f.n_hoop?])
        }
        "conical_roof_weight" => {
            let [g, alpha, s]: [Measured<T>; 3] = measured.as_slice().try_into()?;
            let f = ps::dome::conical_roof_weight_u(g, alpha, s)?;
            Ok(vec![f.n_meridian?, f.n_hoop?])
        }
        "plate" => {
            let [e, h, nu]: [Measured<T>; 3] = measured.as_slice().try_into()?;
            Ok(vec![Plate::new_u(e, h, nu)?.rigidity])
        }
        _ => Err("unknown function".into()),
    }
}
