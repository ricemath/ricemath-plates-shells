/* C function, Excel ID, argument shape, help in consistent units. */
UDF(circular_uniform, CIRCULAR, round, "Solid circular plate under a uniform pressure. E,q: force/area; h,a,r,w: length; slope: rad; mr,mt: moment/length; shear: force/length.")
UDF(annular_uniform, ANNULAR, ring, "Annular plate under a uniform pressure. E,q: force/area; h,a,b,r,w: length; slope: rad; mr,mt: moment/length; shear: force/length.")
UDF(annular_inner_load, ANNULAR_INNER_LOAD, ring, "Annular plate under a line load on the inner edge. E: force/area; p: total force; h,a,b,r,w: length; slope: rad; mr,mt: moment/length; shear: force/length.")
UDF(circular_point, CIRCULAR_LOAD, round, "Solid circular plate under a central point force. E: force/area; p: force; h,a,r,w: length; slope: rad; mr,mt: moment/length; shear: force/length.")
