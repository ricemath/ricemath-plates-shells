import RiceMathPlatesShells

let plate = Plate(e: 210e9, h: 0.01, nu: 0.3)
do {
    let result = try PlatesShells.circularUniform(
        plate: plate, edge: .clamped, a: 0.5, q: 1e4, r: 0.0)
    print("w=\(result.w) mr=\(result.mr)")
    let pressure = try PlatesShells.spherePressure(
        p: Measured(value: 100.0, stdDev: 1.0), radius: Measured(value: 2.0, stdDev: 0.01))
    print("nHoop=\(pressure.nHoop.value) stdDev=\(pressure.nHoop.stdDev) note=\(pressure.nHoop.note)")
    _ = try PlatesShells.spherePressure(p: 100.0, radius: -1.0)
} catch let error as PlatesError {
    print("\(error.kind): \(error.field)")
}
