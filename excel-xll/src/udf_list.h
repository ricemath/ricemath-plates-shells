/* C name, Office.js id, argument shape, help (consistent units). */
UDF(circular_uniform, CIRCULAR, Round, "Solid circular plate under uniform pressure (force/area); radii and thickness: length; E: force/area; output: w, slope, mr, mt, shear.")
UDF(annular_uniform, ANNULAR, Ring, "Annular plate under uniform pressure (force/area); radii and thickness: length; E: force/area; output: w, slope, mr, mt, shear.")
UDF(annular_inner_load, ANNULAR_INNER_LOAD, Ring, "Annular plate under a line load on the inner edge (force/length); radii: length; output: w (length), slope (rad), mr, mt (moment/length), shear (force/length).")
UDF(circular_point, CIRCULAR_LOAD, Round, "Solid circular plate under a central point force (force); radii: length; output: w (length), slope (rad), mr, mt (moment/length), shear (force/length).")
