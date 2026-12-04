//! Numbered WebAssembly calls, with results widened to f64.
#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    fn bits<T: Float>() {
        let p = Plate::new(T::from_f64(2.1e11), T::from_f64(0.013), T::from_f64(0.31)).unwrap();
        let n = T::from_f64;
        macro_rules! check {
            ($id:literal, [$($arg:expr),*], $direct:expr) => {{
                let args = [$($arg),*];
                let expected = $direct.unwrap().map(Float::to_f64).map(f64::to_bits);
                let mut out = vec![999.0];
                call::<T>($id, &args, &mut out).unwrap();
                assert_eq!(out.into_iter().map(f64::to_bits).collect::<Vec<_>>(), expected);
                STATE.with_borrow_mut(|s| s.args = args.to_vec());
                assert_eq!(run::<T>($id), 0);
                STATE.with_borrow(|s| assert_eq!(s.out.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected));
            }};
        }
        let edge = Edge::SimplySupported;
        check!(0, [2.1e11,0.013,0.31,0.0,2.3,7.1,0.8], circular_uniform(&p,edge,n(2.3),n(7.1),n(0.8)));
        check!(1, [2.1e11,0.013,0.31,0.0,2.3,0.4,7.1,0.8], annular_uniform(&p,edge,n(2.3),n(0.4),n(7.1),n(0.8)));
        check!(2, [2.1e11,0.013,0.31,0.0,2.3,0.4,7.1,0.8], annular_inner_load(&p,edge,n(2.3),n(0.4),n(7.1),n(0.8)));
        check!(3, [2.1e11,0.013,0.31,0.0,2.3,7.1,0.8], circular_point(&p,edge,n(2.3),n(7.1),n(0.8)));
        check!(4, [2.1e11,0.013,0.31,0.0,2.3,7.1,0.6,0.8], circular_patch(&p,edge,n(2.3),n(7.1),n(0.6),n(0.8)));
        check!(5, [2.1e11,0.013,0.31,2.3,7.1,-3.2,0.08], cylinder_edge(&p,n(2.3),[n(7.1),n(-3.2)],n(0.08)));
        check!(6, [7.1,2.3,0.8], spherical_dome_weight(n(7.1),n(2.3),n(0.8)));
        check!(7, [7.1,2.3,0.8], spherical_dome_snow(n(7.1),n(2.3),n(0.8)));
        check!(8, [7.1,0.8,2.3], conical_roof_weight(n(7.1),n(0.8),n(2.3)));
        check!(9, [2.1e11,0.013,0.31,2.3,3.2,7.1,0.8,0.3,5.0], levy_simply_supported(&p,[n(2.3),n(3.2)],n(7.1),[n(0.8),n(0.3)],5));
        check!(10, [2.1e11,0.013,0.31,2.3,3.2,7.1,0.8,0.3,5.0], levy_clamped(&p,[n(2.3),n(3.2)],n(7.1),[n(0.8),n(0.3)],5));
        check!(11, [7.1,2.3], sphere_pressure(n(7.1),n(2.3)));
        check!(12, [7.1,2.3], cylinder_pressure(n(7.1),n(2.3)));
        check!(13, [7.1,0.8,2.3], cone_pressure(n(7.1),n(0.8),n(2.3)));
        check!(14, [7.1,2.3,3.2,0.8], ellipsoid_pressure(n(7.1),n(2.3),n(3.2),n(0.8)));
        check!(15, [7.1,2.3,3.2,0.8], torus_pressure(n(7.1),n(2.3),n(3.2),n(0.8)));
        check!(16, [2.1e11,0.013,0.31,2.3,3.2,7.1,0.8,0.3,5.0], navier_uniform(&p,[n(2.3),n(3.2)],n(7.1),[n(0.8),n(0.3)],5));
        check!(17, [2.1e11,0.013,0.31,2.3,3.2,7.1,1.1,1.2,0.4,0.6,0.8,0.3,5.0], navier_patch(&p,[n(2.3),n(3.2)],n(7.1),[n(1.1),n(1.2),n(0.4),n(0.6)],[n(0.8),n(0.3)],5));
        check!(18, [2.1e11,0.013,0.31,2.3,3.2,7.1,1.1,1.2,0.8,0.3,5.0], navier_point(&p,[n(2.3),n(3.2)],n(7.1),[n(1.1),n(1.2)],[n(0.8),n(0.3)],5));
    }
    #[test] fn core_bits_f64() { bits::<f64>(); }
    #[test] fn core_bits_f32() { bits::<f32>(); }
    #[test] fn bad_calls_clear_results() {
        for (id, args) in [(0, vec![]), (19, vec![1.0]), (u32::MAX, vec![]), (11, vec![1.0,2.0,3.0])] {
            STATE.with_borrow_mut(|s| { s.args = args; s.out = vec![9.0]; });
            assert_eq!(run::<f64>(id), 100);
            STATE.with_borrow(|s| { assert!(s.out.is_empty()); assert_eq!(s.detail.code, 100); });
        }
    }
    #[test] fn core_errors() {
        let plate = [2.1e11,0.013,0.31];
        for (id, tail, field, code) in [(0,vec![0.0,-1.0,7.1,0.8],"a",769), (1,vec![0.0,-1.0,0.4,7.1,0.8],"a",769), (3,vec![0.0,-1.0,7.1,0.8],"a",769), (5,vec![-1.0,7.1,-3.2,0.08],"radius",513), (9,vec![-1.0,3.2,7.1,0.8,0.3,5.0],"size",513), (16,vec![-1.0,3.2,7.1,0.8,0.3,5.0],"size",513), (6,vec![7.1,-1.0,0.8],"radius",513), (11,vec![7.1,-1.0],"radius",513)] {
            for f32_mode in [false, true] {
                STATE.with_borrow_mut(|s| { s.args = if id < 6 || id == 9 || id == 16 { plate.to_vec() } else { vec![] }; s.args.extend(&tail); s.out = vec![9.0]; });
                assert_eq!(if f32_mode { rm_platesshells_wasm_call_f32(id) } else { rm_platesshells_wasm_call(id) }, code);
                STATE.with_borrow(|s| { assert!(s.out.is_empty()); assert_eq!(s.detail.code, code); assert_eq!(s.detail.field.iter().take(field.len()).map(|c| c.to_ne_bytes()[0]).collect::<Vec<_>>(), field.as_bytes()); });
            }
        }
    }
    #[test] fn names_follow_exports() {
        let source = include_str!("../../capi/src/lib.rs");
        let exports: Vec<_> = source.split("export!(").skip(1).map(|s| s.split("rm_platesshells_").nth(1).unwrap().split(',').next().unwrap().trim()).collect();
        assert_eq!(exports.len(), FUNCTION_NAMES.len());
        for (name, actual) in exports.iter().zip(FUNCTION_NAMES) { assert_eq!(*name, actual.to_str().unwrap()); }
    }
}
