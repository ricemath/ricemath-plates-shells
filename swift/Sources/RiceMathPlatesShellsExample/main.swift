import RiceMathPlatesShells

func rounded(_ x: Double, _ scale: Double) -> Double { Double(Int64(x * scale + 0.5)) / scale }

let plate = Plate(e: 210e9, h: 0.01, nu: 0.3)
do {
    let result = try PlatesShells.circularUniform(
        plate: plate, edge: .clamped, a: 0.5, q: 1e4, r: 0.0)
    print("w=\(rounded(result.w, 1e10)) mr=\(rounded(result.mr, 1e3))")
    let pressure = try PlatesShells.spherePressure(
        p: Measured(value: 100.0, stdDev: 1.0), radius: Measured(value: 2.0, stdDev: 0.01))
    let hoop = pressure.nHoop
    print("nHoop=\(hoop.value) stdDev=\(rounded(hoop.stdDev, 1e6)) note=\(hoop.note)")
    _ = try PlatesShells.spherePressure(p: 100.0, radius: -1.0)
} catch let error as PlatesError {
    print("\(error.kind): \(error.field)")
}
